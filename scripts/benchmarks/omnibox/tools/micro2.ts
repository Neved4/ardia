const now = Date.UTC(2026, 8, 24);
const history: any[] = []; for (let i = 0; i < 5000; i++) history.push({ url: `https://react${i}.dev/docs/${i}`, title: `React native perf notes ${i}`, favicon: null, visits: 1 + (i % 5), lastVisit: now - i * 1000 });
const bookmarks: any[] = []; for (let i = 0; i < 500; i++) bookmarks.push({ url: `https://bm${i}.example.org/page/${i}`, title: `Bookmark ${i} reading list`, folder: "x" });
const tabs: any[] = []; for (let i = 0; i < 300; i++) tabs.push({ id: `t${i}`, url: `https://tab${i % 200}.dev/`, title: `Tab ${i}`, favicon: null });
const source = { tabs, history, bookmarks };
const mods: Record<string, any> = {};
for (const [k, r] of Object.entries({ base: "/tmp/fuzzy-scratch/base-core/src", after: "/tmp/ardia-ws.U8Rpup/wt/fuzzy/packages/core/src" })) mods[k] = await import(`${r}/suggest.ts`);
const phrase = "react native perf";
const res: Record<string, number[]> = {};
let sink = 0;
for (let r = 0; r < 25; r++) for (const k of ["base", "after"]) {
  const s = mods[k].buildSuggestions;
  const t1 = performance.now(); for (let i = 1; i <= phrase.length; i++) sink += s(phrase.slice(0, i), source, { now }).length; (res[k + " typing"] ??= []).push(performance.now() - t1);
  const t2 = performance.now(); for (let i = 0; i < 20; i++) sink += s("bm4", source, { now }).length; (res[k + " bm4"] ??= []).push((performance.now() - t2) / 20);
}
const med = (xs: number[]) => { const s = [...xs].sort((a, b) => a - b); return s[s.length >> 1]!; };
for (const k of Object.keys(res)) console.log(k.padEnd(14), "median", med(res[k]!).toFixed(3), "min", Math.min(...res[k]!).toFixed(3));
console.log(sink > 0 ? "" : "");
