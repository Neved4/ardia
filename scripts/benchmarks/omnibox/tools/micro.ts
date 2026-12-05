const roots = { base: "/tmp/fuzzy-scratch/base-core/src", after: "/tmp/ardia-ws.U8Rpup/wt/fuzzy/packages/core/src" };
const mods: Record<string, any> = {};
for (const [k, r] of Object.entries(roots)) mods[k] = await import(`${r}/fuzzy.ts`);
const actions = Array.from({ length: 800 }, (_, i) => ({ id: `a${i}`, title: `Action number ${i} for panes and tabs`, keywords: ["cmd", `k${i}`] }));
let sink = 0;
function run(fn: () => void, iters: number) { const t = performance.now(); for (let i = 0; i < iters; i++) fn(); return (performance.now() - t) / iters; }
const res: Record<string, number[]> = {};
for (let r = 0; r < 15; r++) for (const k of Object.keys(mods)) {
  const m = mods[k];
  const fs = run(() => { for (let i = 0; i < 5000; i++) sink += m.fuzzyScore("rnp", `React native perf notes ${i}`); }, 3);
  const ma = run(() => { sink += m.matchActions("panes tab", actions, 3).length; }, 20);
  (res[k + " fuzzy"] ??= []).push(fs); (res[k + " match"] ??= []).push(ma);
}
const med = (xs: number[]) => { const s = [...xs].sort((a, b) => a - b); return s[s.length >> 1]!; };
const min = (xs: number[]) => Math.min(...xs);
for (const k of Object.keys(res)) console.log(k.padEnd(14), "median", med(res[k]!).toFixed(4), "min", min(res[k]!).toFixed(4));
console.log(sink > 0 ? "" : "");
