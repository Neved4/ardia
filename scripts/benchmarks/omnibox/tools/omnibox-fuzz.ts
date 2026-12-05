import * as ref from "/tmp/omnibox-ref-U8/src/omnibox.ts";
import * as neu from "/tmp/ardia-ws.U8Rpup/wt/omnibox/packages/core/src/omnibox.ts";
import { HOSTILE_STRINGS, HOSTILE_VALUES } from "/tmp/ardia-ws.U8Rpup/wt/omnibox/scripts/security/hostile-inputs.mjs";

// Character predicates copied from the new file, checked against the regexes they replace.
const isAsciiLetter = (c: number) => (c >= 97 && c <= 122) || (c >= 65 && c <= 90);
const isDigit = (c: number) => c >= 48 && c <= 57;
const isSchemeChar = (c: number) => isAsciiLetter(c) || isDigit(c) || c === 43 || c === 46 || c === 45;
const isLabelChar = (c: number) => isAsciiLetter(c) || isDigit(c) || c === 45 || c >= 0xa1;
const isLineTerminator = (c: number) => c === 10 || c === 13 || c === 0x2028 || c === 0x2029;
const isSpaceCode = (c: number) =>
  c === 32 || (c >= 9 && c <= 13) || c === 0xa0 || c === 0x1680 || (c >= 0x2000 && c <= 0x200a) ||
  c === 0x2028 || c === 0x2029 || c === 0x202f || c === 0x205f || c === 0x3000 || c === 0xfeff;
let charBad = 0;
for (let c = 0; c < 0x10000; c++) {
  const s = String.fromCharCode(c);
  const checks: [string, boolean, boolean][] = [
    ["letter", isAsciiLetter(c), /^[a-z]$/i.test(s)],
    ["digit", isDigit(c), /^\d$/.test(s)],
    ["scheme", isSchemeChar(c), /^[a-z0-9+.-]$/i.test(s)],
    ["label", isLabelChar(c), /^[a-z0-9\u00a1-\uffff-]$/i.test(s)],
    ["lineterm", isLineTerminator(c), /^[\n\r\u2028\u2029]$/.test(s)],
    ["space", isSpaceCode(c), /^\s$/.test(s)],
  ];
  for (const [name, a, b] of checks) if (a !== b) { charBad++; if (charBad < 10) console.log("CHAR MISMATCH", name, c.toString(16)); }
}
console.log("char predicates exhaustive mismatches:", charBad);

let seed = 12345;
const rnd = () => ((seed = (seed * 1103515245 + 12345) & 0x7fffffff) / 0x7fffffff);
const pick = <T,>(xs: T[]): T => xs[Math.floor(rnd() * xs.length)]!;
const ALPHA = ["a","b","Z","k","K","x","0","1","9","-","-","_",".",".",".",":",":","/","/","?","#","[","]","@"," "," ","\t","\n","\r","\u00a0","\u2028","\u3000","\u00ad","\ud800","\udc00","é","ſ","\u212a","\u0130","\0","\x7f","\u00ff","%","=","&","+","~","$","{","}","\\","'","\"","`","<",">","|","^"];
const WORDS = ["http://","https://","HTTP://","javascript:","JavaScript:","vbscript:","view-source:","about:","data:","mailto:","tel:","sms:","ardia://","chrome://","file://","ftp://","localhost","com","org","wikipedia.org","en.wikipedia.org/wiki/","xn--bcher-kva","xn--","example.","github.io","printer.local","x.test","a.internal","home.arpa","192.168.0.1","256.1.1.1","[::1]","[fe80::1]","/wiki/","?q=","#frag","%s","www.","co.uk","ai","photography","1","65535","65536",":8080",":0",":443",":80",":99999",":123456","//","/ ","://"];
const randomString = () => {
  const n = 1 + Math.floor(rnd() * 14);
  let s = "";
  for (let i = 0; i < n; i++) s += rnd() < 0.3 ? pick(WORDS) : pick(ALPHA);
  return s;
};
const randomUnits = () => {
  const n = 1 + Math.floor(rnd() * 8);
  let s = "";
  for (let i = 0; i < n; i++) s += String.fromCharCode(Math.floor(rnd() * 0x10000));
  return s;
};
const structured = () => {
  const scheme = pick(["", "", "https://", "http://", "HTTPS://", "/", "//", "ftp://", "javascript:", "file://", "about:", "chrome://", "ardia://", "x-foo://", "view-source:http://"]);
  const host = pick(["example.com", "Example.COM", "localhost", "192.168.1.1", "[::1]", "a-.com", "-a.com", "a..com", "ex ample.com", "example.co.uk", "printer.local", "xn--bcher-kva.de", "1.2.3", "10", "github.com.", "x.test", "en.wikipedia.org", "a.b.c.d.zz", "bücher.de", "a_b.com", "é.fr", "wiki.org", "ＡＢ.com"]);
  const port = pick(["", "", "", ":80", ":443", ":8080", ":0", ":65536", ":99999", ":1", ":", ":x"]);
  const path = pick(["", "", "/", "/a", "/a/b", "/My File.html", "/wiki/Jim Beam", "/a\nb", "/\u2028x"]);
  const query = pick(["", "", "?", "?q=1", "?q=a b", "?#", "?x", "?a=1&b=2", "?\n"]);
  const frag = pick(["", "", "#", "#x", "#\n", "# Chapter 2", "#a\u2028b", "#\r"]);
  return scheme + host + port + path + query + frag;
};
const corpus: string[] = [];
for (const h of HOSTILE_STRINGS) corpus.push(h.value as string);
for (const v of HOSTILE_VALUES) if (typeof v.value === "string") corpus.push(v.value as string);
for (let i = 0; i < 120000; i++) corpus.push(randomString());
for (let i = 0; i < 30000; i++) corpus.push(randomUnits());
for (let i = 0; i < 60000; i++) corpus.push(structured());
const extra = ["", " ", "  ", "?", "? ", "?a", "/", "//", "/ ", "a", "localhost", "about:blank", "https://x.com/home", "react native 12", "example.com/a b", "javascript:alert(1)", "java\tscript:alert(1)", "\u0001javascript:x", "jav\nascript:1"];
corpus.push(...extra);

const SEARCHES = ["https://search.example/?q=%s", "https://x.test/%s/%s", "https://y.example/?q=", "", "%s", "https://www.google.com/search?q=%s&x=$&", "https://a.b/$1%s"];
const show = (v: unknown) => JSON.stringify(v);
let bad = 0, total = 0;
const fail = (name: string, input: unknown, a: unknown, b: unknown) => { bad++; if (bad <= 25) console.log("MISMATCH", name, show(input).slice(0, 160), "ref=", show(a).slice(0, 160), "new=", show(b).slice(0, 160)); };
const cmp = (name: string, input: unknown, f: (m: typeof ref) => unknown) => {
  total++;
  let a: unknown, b: unknown;
  try { a = f(ref as any); } catch (e) { a = "THROW " + (e as Error).name; }
  try { b = f(neu as any); } catch (e) { b = "THROW " + (e as Error).name; }
  if (show(a) !== show(b)) fail(name, input, a, b);
};
for (const s of corpus) {
  cmp("fixupUrl", s, (m: any) => m.fixupUrl(s));
  cmp("classifyPaste", s, (m: any) => m.classifyPaste(s));
  cmp("spacedAddressGuess", s, (m: any) => m.spacedAddressGuess(s));
  cmp("hasKnownScheme", s, (m: any) => m.hasKnownScheme(s));
  cmp("hostOf", s, (m: any) => m.hostOf(s));
  cmp("isJavaScriptUrl", s, (m: any) => m.isJavaScriptUrl(s));
  cmp("withoutJavaScriptScheme", s, (m: any) => m.withoutJavaScriptScheme(s));
  cmp("sanitizePaste", s, (m: any) => m.sanitizePaste(s));
  cmp("searchUrlFor", s, (m: any) => m.searchUrlFor("https://s.example/?q=%s", s));
  cmp("urlForDisplay", s, (m: any) => m.urlForDisplay(s));
  cmp("breadcrumb", s, (m: any) => m.breadcrumb(s, "Title | Site"));
  cmp("sameAddress", s, (m: any) => m.sameAddress(s, "https://" + s));
  cmp("asciiHostOf", s, (m: any) => m.asciiHostOf(s));
  for (const t of SEARCHES) cmp("resolveInput:" + t, s, (m: any) => m.resolveInput(s, t));
}
console.log("comparisons:", total, "mismatches:", bad);
