// Differential check: baseline (HEAD) vs worktree. Usage: node --no-warnings diff-check.ts <baselineCore> <newCore>
const [basePath, newPath] = process.argv.slice(2);
const A = await import(`${basePath}/src/omnibox.ts`);
const N = await import(`${newPath}/src/omnibox.ts`);
let seed = 0x9e3779b9;
const rnd = () => { seed |= 0; seed = (seed + 0x6d2b79f5) | 0; let t = Math.imul(seed ^ (seed >>> 15), 1 | seed); t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t; return ((t ^ (t >>> 14)) >>> 0) / 4294967296; };
const pick = <T,>(xs: T[]): T => xs[Math.floor(rnd() * xs.length)]!;
const tokens = ["a", "Z", "k", "0", "9", ".", ":", "/", "//", " ", "\t", "\n", "\u00a0", "\u3000", "\ufeff", "\u2028", "?", "#", "[", "]", "::1", "%", "%s", "$&", "@", "-", "+", "_",
  "localhost", "example.com", "ex-ample.co.uk", "my.local", "a.test", "https://", "http://", "ftp://", "ws://", "javascript:", "JAVASCRIPT:", "\u0001", "view-source:", "about:blank", "about:", "data:", "mailto:",
  "tel:", "chrome://", "ardia://", "xn--p1ai", "\u00e9", "\u00a1", "\uffff", "\ud83d\ude00", "\ud800", "\udc00", "192.168.0.1", "999.1.1.1", "65535", "http", "com", "org", "wikipedia.org", "ftp", "\r", "\v", "\u2000", "\u202f"];
const N_CASES = 60000;
const inputs: string[] = [];
for (let i = 0; i < N_CASES; i++) {
  const n = 1 + Math.floor(rnd() * 9);
  let s = "";
  for (let k = 0; k < n; k++) s += pick(tokens);
  if (rnd() < 0.15) s = pick(tokens) + s;
  inputs.push(s);
}
const templates = ["https://duckduckgo.com/?q=%s", "https://x.test/search", "https://a/%s/%s", "%s$&"];
let mismatches = 0, checks = 0;
const report = (fn: string, input: string, a: unknown, b: unknown) => { if (JSON.stringify(a) !== JSON.stringify(b)) { mismatches++; if (mismatches <= 10) console.log("MISMATCH", fn, JSON.stringify(input), JSON.stringify(a), JSON.stringify(b)); } };
for (const s of inputs) {
  checks++; report("fixupUrl", s, A.fixupUrl(s), N.fixupUrl(s));
  for (const t of templates) { checks++; report(`resolveInput[${t}]`, s, A.resolveInput(s, t), N.resolveInput(s, t)); }
  checks++; report("classifyPaste", s, A.classifyPaste(s), N.classifyPaste(s));
  checks++; report("hasKnownScheme", s, A.hasKnownScheme(s), N.hasKnownScheme(s));
  checks++; report("searchUrlFor", s, A.searchUrlFor("https://q/%s", s), N.searchUrlFor("https://q/%s", s));
}
console.log(`inputs=${inputs.length} checks=${checks} mismatches=${mismatches}`);
process.exit(mismatches ? 1 : 0);
