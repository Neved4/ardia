// Shared omnibox benchmark. Usage: node --no-warnings bench/omnibox-bench.ts <repo>/packages/core
// Runs each scenario N times after warm-up and prints the median ms per iteration.
const root = process.argv[2];
if (!root) throw new Error("pass packages/core path");
const { buildSuggestions } = await import(`${root}/src/suggest.ts`);
const { matchActions, fuzzyScore } = await import(`${root}/src/fuzzy.ts`);
const { fixupUrl, resolveInput } = await import(`${root}/src/omnibox.ts`);

const now = Date.UTC(2026, 8, 24);
const history = [] as any[];
for (let i = 0; i < 5000; i++) history.push({ url: `https://react${i}.dev/docs/${i}`, title: `React native perf notes ${i}`, favicon: null, visits: 1 + (i % 5), lastVisit: now - i * 1000 });
const bookmarks = [] as any[];
for (let i = 0; i < 500; i++) bookmarks.push({ url: `https://bm${i}.example.org/page/${i}`, title: `Bookmark ${i} reading list`, folder: "x" });
const tabs = [] as any[];
for (let i = 0; i < 300; i++) tabs.push({ id: `t${i}`, url: `https://tab${i % 200}.dev/`, title: `Tab ${i}`, favicon: null });
const source = { tabs, history, bookmarks };
const actions = [] as any[];
for (let i = 0; i < 800; i++) actions.push({ id: `a${i}`, title: `Action number ${i} for panes and tabs`, keywords: ["cmd", `k${i}`] });

function median(xs: number[]) { const s = [...xs].sort((a, b) => a - b); return s[s.length >> 1]!; }
function time(name: string, iters: number, fn: () => void) {
  for (let i = 0; i < 3; i++) fn();
  const samples: number[] = [];
  for (let r = 0; r < 7; r++) { const t = performance.now(); for (let i = 0; i < iters; i++) fn(); samples.push((performance.now() - t) / iters); }
  console.log(`${name.padEnd(34)} ${median(samples).toFixed(4)} ms`);
}
const phrase = "react native perf";
time("typing phrase (19 keystrokes)", 1, () => { for (let i = 1; i <= phrase.length; i++) buildSuggestions(phrase.slice(0, i), source, { now }); });
time("single query 'react' (5k hist)", 20, () => buildSuggestions("react", source, { now }));
time("single query 'bm4' (bookmarks)", 20, () => buildSuggestions("bm4", source, { now }));
time("matchActions 800 actions", 20, () => matchActions("panes tab", actions, 3));
time("fuzzyScore x 5000", 5, () => { for (let i = 0; i < 5000; i++) fuzzyScore("rnp", `React native perf notes ${i}`); });
time("fixupUrl x 2000", 5, () => { for (let i = 0; i < 2000; i++) fixupUrl(`example${i}.com/path?q=${i}`); });
time("resolveInput x 2000", 5, () => { for (let i = 0; i < 2000; i++) resolveInput(`react native ${i}`, "https://duckduckgo.com/?q=%s"); });
