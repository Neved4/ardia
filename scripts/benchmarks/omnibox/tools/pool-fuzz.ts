const root = process.argv[2]!;
const pt = await import(`${root}/src/pageText.ts`);
const cp = await import(`${root}/src/candidatePool.ts`);
const parts = ["http", "https", "HTTP", "Https", "ftp", "h", "s", ":", "/", "//", "://", "?", "#", "a", "H", "T", "P", "S", "x.com", "@", " ", "\n", "%", "é", "\uD83D\uDE00", ""];
let seed = 7; const rnd = (n: number) => { seed = (seed * 1103515245 + 12345) & 0x7fffffff; return seed % n; };
let checked = 0, bad = 0;
const check = (u: string) => {
  // savedVisit uses rootSlashed as key; compare through a one-row history
  const rows = [{ url: u, title: "t", visits: 1, lastVisit: 1, favicon: null }];
  const hit = cp.savedVisit(rows as any, u);
  const expect = pt.withRootSlash(u) === pt.withRootSlash(u);
  checked++;
  if (hit !== rows[0]) { bad++; if (bad < 5) console.log("miss", JSON.stringify(u)); }
  // direct comparison: key normalization must match regex for stored row vs probe variants
  const probe = u.slice(0, rnd(u.length + 1));
  const a = cp.savedVisit(rows as any, probe);
  const b = pt.withRootSlash(probe) === pt.withRootSlash(u) ? rows[0] : undefined;
  if (a !== b) { bad++; if (bad < 5) console.log("mismatch", JSON.stringify(probe), JSON.stringify(u)); }
};
for (let i = 0; i < 300000; i++) { let u = ""; const n = 1 + rnd(7); for (let k = 0; k < n; k++) u += parts[rnd(parts.length)]; check(u); }
for (const u of ["http://", "https://", "HTTP://a", "https://a/", "https://a?x", "https://a#f", "https://a/b?c", "http:/x", "https:/", "ftp://a", "https://", "https:/?", "https://?", "http://a#", "hTtPs://ab"]) check(u);
console.log({ checked, bad });
