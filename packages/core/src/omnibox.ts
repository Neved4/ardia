import { appUrlOrigin, toAppUrl } from "./appUrls.ts";
import { cleanUrl } from "./cleanUrl.ts";
import { displayHost, punycodeEncode } from "./idn.ts";
import { PSL_TLDS } from "./tlds.ts";

type ParsedUrl = { scheme: string; host: string; port: string; path: string; query: string; hash: string };

const URL_PARTS = /^([a-z][a-z0-9+.-]*):\/\/(?:[^@/?#]*@)?(\[[^\]]*\]|[^:/?#]*)(?::(\d+))?([^?#]*)(\?[^#]*)?(#.*)?$/i;

function parseUrl(url: string): ParsedUrl | null {
  const m = URL_PARTS.exec(url.trim());
  if (!m) return null;
  return { scheme: m[1]!.toLowerCase(), host: m[2]!.toLowerCase(), port: m[3] ?? "", path: m[4] ?? "", query: m[5] ?? "", hash: m[6] ?? "" };
}

export function hostOf(url: string): string {
  return (parseUrl(url)?.host ?? "").replace(/^www\./, "");
}

const KNOWN_SCHEMES = new Set([
  "http", "https", "file", "about", "data", "blob", "mailto", "tel", "sms", "facetime", "ftp", "view-source",
  "ardia", "chrome", "chrome-extension", "devtools", "x-apple.systempreferences", "itms-apps", "slack", "zoommtg", "vscode",
  "cursor", "notion", "figma", "spotify", "linear", "obsidian", "raycast",
]);

const NON_SEARCH_EXTRA_SCHEMES = new Set(["javascript", "vbscript", "edge"]);
const PASSTHROUGH_SCHEMES = new Set(["about", "data", "mailto", "tel", "sms", "facetime", "view-source"]);

// Character tests as code unit ranges. Each matches the regex it replaces for every UTF-16 code unit.
const isAsciiLetter = (c: number) => (c >= 97 && c <= 122) || (c >= 65 && c <= 90);
const isDigit = (c: number) => c >= 48 && c <= 57;
const isSchemeChar = (c: number) => isAsciiLetter(c) || isDigit(c) || c === 43 || c === 46 || c === 45;
const isLabelChar = (c: number) => isAsciiLetter(c) || isDigit(c) || c === 45 || c >= 0xa1;
const isSpaceCode = (c: number) =>
  c === 32 || (c >= 9 && c <= 13) || c === 0xa0 || c === 0x1680 || (c >= 0x2000 && c <= 0x200a) ||
  c === 0x2028 || c === 0x2029 || c === 0x202f || c === 0x205f || c === 0x3000 || c === 0xfeff;

function hasSpace(text: string): boolean {
  for (let i = 0; i < text.length; i++) if (isSpaceCode(text.charCodeAt(i))) return true;
  return false;
}

// The index of the colon that ends a leading scheme, or -1. Same language as /^[a-z][a-z0-9+.-]*:/i.
function schemeEnd(input: string): number {
  if (!isAsciiLetter(input.charCodeAt(0))) return -1;
  let i = 1;
  while (isSchemeChar(input.charCodeAt(i))) i++;
  return input.charCodeAt(i) === 58 ? i : -1;
}

export function hasKnownScheme(input: string): boolean {
  const end = schemeEnd(input);
  if (end === -1) return false;
  const scheme = input.slice(0, end).toLowerCase();
  return input.startsWith("://", end) || KNOWN_SCHEMES.has(scheme) || NON_SEARCH_EXTRA_SCHEMES.has(scheme);
}

const LOCAL_TLDS = new Set(["meta", "local", "localhost", "test", "internal", "lan"]);
let registries: Set<string> | undefined;
const knownTld = (tld: string) => LOCAL_TLDS.has(tld) || (registries ??= new Set(PSL_TLDS.split(/\s+/))).has(tld);

const LOCAL_SUFFIXES = [".local", ".localhost", ".test", ".internal", ".lan", ".home.arpa"];

const isIPv4 = (host: string) =>
  isDigit(host.charCodeAt(0)) && /^(\d{1,3}\.){3}\d{1,3}$/.test(host) && host.split(".").every((octet) => Number(octet) <= 255);

function isLocalHost(host: string): boolean {
  return (
    host === "localhost" ||
    !host.includes(".") ||
    host.startsWith("[") ||
    isIPv4(host) ||
    LOCAL_SUFFIXES.some((suffix) => host.endsWith(suffix))
  );
}

function isLabel(part: string): boolean {
  const last = part.length - 1;
  if (last < 0 || part.charCodeAt(0) === 45 || part.charCodeAt(last) === 45) return false;
  for (let i = 0; i <= last; i++) if (!isLabelChar(part.charCodeAt(i))) return false;
  return true;
}

function everyLabel(s: string): boolean {
  for (let start = 0; ; ) {
    const dot = s.indexOf(".", start);
    if (!isLabel(s.slice(start, dot === -1 ? undefined : dot))) return false;
    if (dot === -1) return true;
    start = dot + 1;
  }
}

const XN_TLD = /^xn--[a-z0-9-]+$/i;
const isTld = (part: string) => (isLabel(part) && !isDigit(part.charCodeAt(0))) || XN_TLD.test(part);

function isHostName(name: string): boolean {
  if (name.toLowerCase() === "localhost" || (name.charCodeAt(0) === 91 && /^\[[0-9a-f:.]+\]$/i.test(name)) || isIPv4(name)) return true;
  const dot = name.lastIndexOf(".");
  return dot === -1 ? isLabel(name) : everyLabel(name.slice(0, dot)) && isTld(name.slice(dot + 1));
}

type HostMatch = { authority: string; name: string; port: string };

// Index of the first / ? or #, or -1.
function firstDelimiter(input: string): number {
  for (let i = 0; i < input.length; i++) {
    const c = input.charCodeAt(i);
    if (c === 47 || c === 63 || c === 35) return i;
  }
  return -1;
}

// True when text from colon on is :1 to :5 digits, the same as /^:\d{1,5}$/.
function isPortSuffix(authority: string, colon: number): boolean {
  const digits = authority.length - colon - 1;
  if (digits < 1 || digits > 5) return false;
  for (let i = colon + 1; i < authority.length; i++) if (!isDigit(authority.charCodeAt(i))) return false;
  return true;
}

function matchHost(input: string): HostMatch | null {
  const end = firstDelimiter(input);
  const authority = end === -1 ? input : input.slice(0, end);
  const colon = authority.lastIndexOf(":");
  const port = colon !== -1 && isPortSuffix(authority, colon) ? authority.slice(colon) : "";
  const bare = port ? authority.slice(0, colon) : authority;
  const name = bare.endsWith(".") ? bare.slice(0, -1) : bare;
  return isHostName(name) ? { authority, name, port } : null;
}

const JAVASCRIPT_URL = /^(?:view-source:)?javascript:/i;
const JAVASCRIPT_PREFIX = /^[\u0000-\u0020\u007f]*javascript:/i;

export const isJavaScriptUrl = (url: string) => JAVASCRIPT_URL.test(url.replace(/^[\u0000-\u0020]+/, "").replace(/[\t\n\r]/g, ""));

export function withoutJavaScriptScheme(text: string): string {
  let out = text;
  while (JAVASCRIPT_PREFIX.test(out)) out = out.replace(JAVASCRIPT_PREFIX, "");
  return out;
}

export function fixupUrl(raw: string): string | null {
  const url = fixup(raw);
  if (!url) return null;
  // An http or https address is never a script address and maps to itself, so the two checks below are skipped.
  if (url.startsWith("http://") || url.startsWith("https://")) return url;
  return isJavaScriptUrl(url) ? null : toAppUrl(url);
}

type SpacedAddress = { escaped: string; certain: boolean };

const WIKI_HOST = /(^|\.)(wikipedia|wiktionary|wikimedia|wikiquote|wikibooks|wikisource|wikinews|wikiversity|wikivoyage|wikidata|mediawiki)\.org$/;

function spacedAddress(input: string): SpacedAddress | null {
  if (!input.includes(" ")) return null;
  const end = firstDelimiter(input);
  if (end <= 0 || input.slice(0, end).includes(" ") || input.startsWith("/ ", end) || /[^\S ]/.test(input)) return null;
  const host = matchHost(input);
  if (!host) return null;
  const name = host.name.toLowerCase();
  if (KNOWN_SCHEMES.has(name) || name === "javascript") return null;
  const port = Number(host.port.slice(1));
  if (host.port && (port < 1 || port > 65535)) return null;
  const dotted = name.includes(".") && !/^[\d.]+$/.test(name);
  const ip = name.startsWith("[") || isIPv4(name);
  const local = name === "localhost" || ip || (!!host.port && !(dotted && !isLocalHost(name) && (port === 80 || port === 443)));
  if (!dotted && !local) return null;
  const rest = input.slice(host.authority.length);
  const wiki = WIKI_HOST.test(name) && /^\/wiki\/[^\s/?#]/.test(rest);
  const certain = local || wiki || /^[^\s?#]*\?(?:[^\s#]*&)?[^\s#&=]+=/.test(rest);
  return { escaped: input.replace(/ /g, "%20"), certain };
}

const asciiLabel = (label: string) =>
  /^[\x00-\x7f]*$/.test(label) ? label.replace(/[A-Z]+/g, (upper) => upper.toLowerCase()) : `xn--${punycodeEncode(Array.from(label.normalize("NFKC"), (c) => c.toLowerCase()).join(""))}`;

function addressKey(url: string): string {
  const m = /^([a-z][a-z0-9+.-]*):\/\/([^/?#]*)(.*)$/i.exec(url.trim());
  if (!m) return url.trim();
  const scheme = m[1]!.toLowerCase();
  const web = scheme === "http" || scheme === "https";
  const defaultPort = scheme === "https" ? 443 : scheme === "http" ? 80 : -1;
  const authority = m[2]!.replace(/^[^:@[\]]+/, (host) => host.split(".").map(asciiLabel).join(".")).replace(/[A-Z]+/g, (upper) => upper.toLowerCase()).replace(/:(\d+)$/, (port, digits: string) => (!web ? port : Number(digits) === defaultPort ? "" : `:${Number(digits)}`));
  const rest = web && !m[3]!.startsWith("/") ? `/${m[3]}` : m[3]!;
  return `${scheme}://${authority}${rest}`;
}

export const sameAddress = (a: string, b: string) => addressKey(a) === addressKey(b);

export const asciiHostOf = (url: string) => hostOf(url).replace(/\.$/, "").split(".").map(asciiLabel).join(".");

export function spacedAddressGuess(raw: string): string | null {
  const spaced = spacedAddress(raw.trim());
  return spaced && !spaced.certain ? fixupUrl(spaced.escaped) : null;
}

// Same language as /^([a-z][a-z0-9+.-]*:\/\/|\/[^\s/])/i
function startsWithAddressHead(input: string): boolean {
  const end = schemeEnd(input);
  if (end !== -1 && input.startsWith("//", end + 1)) return true;
  return input.charCodeAt(0) === 47 && input.length > 1 && input[1] !== "/" && !isSpaceCode(input.charCodeAt(1));
}

// Index of the first ? or #, or the length when neither occurs.
function pathEnd(rest: string): number {
  for (let i = 0; i < rest.length; i++) {
    const c = rest.charCodeAt(i);
    if (c === 63 || c === 35) return i;
  }
  return rest.length;
}

function fixup(raw: string): string | null {
  const trimmed = raw.trim();
  const spaced = spacedAddress(trimmed);
  const input = spaced?.certain ? spaced.escaped : trimmed;
  if (!input || (hasSpace(input) && !startsWithAddressHead(input))) return null;

  const end = schemeEnd(input);
  const scheme = end === -1 ? undefined : input.slice(0, end).toLowerCase();
  if (scheme && PASSTHROUGH_SCHEMES.has(scheme)) return input;
  if (scheme && KNOWN_SCHEMES.has(scheme) && (input.startsWith("//", end + 1) || !isDigit(input.charCodeAt(end + 1)))) {
    return scheme + input.slice(end).replace(/\s/g, "%20");
  }
  if (scheme && !KNOWN_SCHEMES.has(scheme) && input.startsWith("//", end + 1)) return input;
  if (input.startsWith("/") && !input.startsWith("//")) return `file://${input.replace(/\s/g, "%20")}`;

  if (!/[.:/?#[]/.test(input)) return input.toLowerCase() === "localhost" ? `http://${input}` : null;
  const host = matchHost(input);
  if (!host) return null;
  const name = host.name.toLowerCase();
  const numeric = /^[\d.]+$/.test(name);
  if (numeric && !name.includes(".")) return null;
  const dotted = name.includes(".") && !numeric && name.charCodeAt(0) !== 91;
  const tld = dotted ? name.slice(name.lastIndexOf(".") + 1) : "";
  const special = name === "localhost" || name.charCodeAt(0) === 91 || numeric;
  const proto = () => (isLocalHost(name) ? "http" : "https");
  if (special || (dotted && (knownTld(tld) || tld.startsWith("xn--")))) return `${proto()}://${input}`;

  const rest = input.slice(host.authority.length);
  if (!host.port && !rest.includes("/") && !rest.includes("?") && !rest.includes("#")) return null;
  const path = rest.slice(0, pathEnd(rest));
  const qi = rest.indexOf("?");
  const hi = rest.indexOf("#");
  // Whitespace never reaches this point, so /\?[^#]*/ and /#.*/ read to the end of the input.
  const hasQuery = qi !== -1 && qi + 1 < rest.length && rest.charCodeAt(qi + 1) !== 35;
  const hasFragment = hi !== -1 && hi + 1 < rest.length;
  const parts = (host.port ? 1 : 0) + (path ? 1 : 0) + (hasQuery ? 1 : 0) + (hasFragment ? 1 : 0);
  return host.port || path.endsWith("/") || parts > 1 ? `${proto()}://${input}` : null;
}

const SURROGATE_PAIR_OR_LONE = /[\uD800-\uDBFF][\uDC00-\uDFFF]|[\uD800-\uDFFF]/g;

function hasSurrogate(text: string): boolean {
  for (let i = 0; i < text.length; i++) {
    const c = text.charCodeAt(i);
    if (c >= 0xd800 && c <= 0xdfff) return true;
  }
  return false;
}

const wellFormed = (text: string) => (hasSurrogate(text) ? text.replace(SURROGATE_PAIR_OR_LONE, (unit) => (unit.length === 2 ? unit : "\uFFFD")) : text);

// Same result as template.replace(/%s/g, q) with no regex. encodeURIComponent output never holds a "$".
export function searchUrlFor(template: string, query: string): string {
  const q = encodeURIComponent(wellFormed(query.trim()));
  let at = template.indexOf("%s");
  if (at === -1) return template + q;
  let out = "";
  let from = 0;
  while (at !== -1) {
    out += template.slice(from, at) + q;
    from = at + 2;
    at = template.indexOf("%s", from);
  }
  return out + template.slice(from);
}

export function resolveInput(raw: string, search: string): string {
  const input = raw.trim();
  if (!input) return "";
  if (input.startsWith("?")) return input.length > 1 ? searchUrlFor(search, input.slice(1)) : "";
  return fixupUrl(input) ?? searchUrlFor(search, input);
}

export type PasteAction = { kind: "go"; url: string } | { kind: "search"; query: string };

export function classifyPaste(text: string): PasteAction | null {
  const trimmed = withoutJavaScriptScheme(text.trim()).trim();
  if (!trimmed) return null;
  const url = /\s/.test(trimmed) && !spacedAddress(trimmed)?.certain ? null : fixupUrl(trimmed);
  if (url && !/^(about|data):/i.test(url)) return { kind: "go", url: cleanUrl(url) };
  return { kind: "search", query: trimmed.replace(/\s+/g, " ").slice(0, 2000) };
}

export function sanitizePaste(text: string): string {
  if (!text) return "";
  const parts = text.trim().split(/(\s+)/);
  if (parts.length === 1 && !parts[0]) return " ";
  const spaced = parts.some((part, i) => i % 2 === 1 && !/[\r\n]/.test(part));
  return withoutJavaScriptScheme(parts.map((part, i) => (i % 2 === 0 || !/[\r\n]/.test(part) ? part : spaced ? " " : "")).join("")).trimStart();
}

const DEFAULT_PORTS: Record<string, string> = { http: "80", https: "443", ws: "80", wss: "443", ftp: "21" };

export function breadcrumb(url: string, title?: string): { host: string; trail: string[] } {
  const parsed = parseUrl(url);
  const app = appUrlOrigin(url);
  const port = parsed?.port && parsed.port !== DEFAULT_PORTS[parsed.scheme] ? `:${parsed.port}` : "";
  const host = app ?? (parsed ? displayHost(parsed.host).replace(/^www\./, "") + port : url);
  const seen = new Set([host.toLowerCase(), ...(app && parsed ? [parsed.host] : [])]);
  const trail = (title ?? "")
    .split(/\s[|/·–—-]\s/)
    .map((s) => s.trim())
    .filter((s) => {
      const key = s.toLowerCase();
      if (!s || seen.has(key)) return false;
      seen.add(key);
      return true;
    });
  return { host, trail };
}

export function urlForDisplay(url: string): string {
  if (appUrlOrigin(url)) return toAppUrl(url).replace(/^([^/]*\/\/[^/?#]*)\/(?=[?#]|$)/, "$1");
  const authority = /^[a-z][a-z0-9+.-]*:\/\//i.exec(url);
  const rest = authority ? url.slice(authority[0].length).replace(/^[^/?#]*@/, "") : url;
  const host = /^[^/?#:]*/.exec(rest)![0];
  return (displayHost(host) + rest.slice(host.length)).replace(/^www\./i, "");
}
