import fs from "node:fs";
const f = "src/candidatePool.ts";
let s = fs.readFileSync(f, "utf8");
const must = (a, b) => { if (!s.includes(a)) throw new Error("missing: " + a.slice(0, 60)); s = s.replace(a, b); };
must(`import { logVisits, pageText, pageTexts, tabPageText, type PageText, withRootSlash } from "./pageText.ts";`,
     `import { logVisits, pageText, pageTexts, tabPageText, type PageText } from "./pageText.ts";`);
must(`const SLICE_CHECK = 64;\n`, `const SLICE_CHECK = 64;

// Same result as withRootSlash in pageText.ts (add "/" after a bare http(s) host), without a regex.
function schemeEnd(url: string): number {
  if (url.length < 7) return 0;
  if ((url.charCodeAt(0) | 32) !== 104 || (url.charCodeAt(1) | 32) !== 116 || (url.charCodeAt(2) | 32) !== 116 || (url.charCodeAt(3) | 32) !== 112) return 0;
  const s = (url.charCodeAt(4) | 32) === 115 ? 5 : 4;
  return url.startsWith("://", s) ? s + 3 : 0;
}

function rootSlashed(url: string): string {
  const start = schemeEnd(url);
  if (start === 0) return url;
  for (let i = start; i < url.length; i++) {
    const c = url.charCodeAt(i);
    if (c === 47) return url;
    if (c === 63 || c === 35) return url.slice(0, i) + "/" + url.slice(i);
  }
  return url + "/";
}
`);
s = s.split("withRootSlash(").join("rootSlashed(");
fs.writeFileSync(f, s);
