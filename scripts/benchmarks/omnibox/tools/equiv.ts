import assert from "node:assert/strict";
const root = "/tmp/ardia-ws.U8Rpup/wt/fuzzy/packages/core/src";
const impl = await import(`${root}/fuzzy.ts`);
const ref = await import(`${root}/fuzzy.reference.ts`);
let seed = 7;
const next = () => ((seed = (Math.imul(seed, 1664525) + 1013904223) >>> 0) / 4294967296);
const pick = <T,>(l: readonly T[]): T => l[Math.floor(next() * l.length)]!;
const PIECES = ["a", "b", "ab", "re", "react", "New", "TAB", "tab", "9", "0", "x1", "café", "İstanbul", "K", "ſ", "ß", "Ω", " ", "  ", "-", "(", ")", "+", "\t", "é", "naïve", "😀", "c++", "k", "cmd", "qu", "xyz"];
const rnd = (n: number) => Array.from({ length: n }, () => pick(PIECES)).join(pick(["", " ", "-", ""]));
let fuzzyChecks = 0, matchChecks = 0, hits = 0;
for (let iter = 0; iter < 4000; iter++) {
  const text = rnd(1 + Math.floor(next() * 6));
  const q = rnd(1 + Math.floor(next() * 3));
  assert.equal(impl.fuzzyScore(q, text), ref.fuzzyScore(q, text), JSON.stringify([q, text]));
  fuzzyChecks++;
}
const limits: any[] = [3, 1, 2, 5, 100, 0, -1, 2.5, Infinity, NaN, undefined];
for (let iter = 0; iter < 600; iter++) {
  const actions = Array.from({ length: Math.floor(next() * 40) }, (_, i) => ({ id: `a${i}`, title: rnd(1 + Math.floor(next() * 4)), ...(next() < 0.5 ? { keywords: [rnd(2), rnd(1)] } : {}) }));
  for (let n = 0; n < 15; n++) {
    const q = rnd(1 + Math.floor(next() * 3));
    const lim = pick(limits);
    const want = ref.matchActions(q, actions, lim);
    const got = impl.matchActions(q, actions, lim);
    assert.deepStrictEqual(got, want, JSON.stringify([q, lim]));
    hits += want.length; matchChecks++;
  }
}
// in-place keyword content edit must be seen
const acts: any[] = [{ id: "z", title: "Zoom", keywords: ["alpha"] }];
assert.deepStrictEqual(impl.matchActions("beta", acts), ref.matchActions("beta", acts));
acts[0].keywords[0] = "beta";
assert.deepStrictEqual(impl.matchActions("beta", acts), ref.matchActions("beta", acts));
console.log({ fuzzyChecks, matchChecks, hits, ok: true });
