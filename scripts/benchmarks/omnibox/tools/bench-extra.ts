// Micro-benchmarks for the page-match and bang code. Not committed.
import { bangTable, findBang } from "./src/bangs.ts";
import { poolFor } from "./src/candidatePool.ts";
import { matchScore, matchScoreWord, parseQuery } from "./src/pageMatch.ts";
import { pageText } from "./src/pageText.ts";
import { buildSuggestions } from "./src/suggest.ts";
import { BANG_LIST as bangList } from "./src/bangList.ts";

const now = Date.UTC(2026, 8, 24);
const history = [] as any[];
for (let i = 0; i < 5000; i++) history.push({ url: `https://react${i}.dev/docs/${i}`, title: `React native perf notes ${i}`, favicon: null, visits: 1 + (i % 5), lastVisit: now - i * 1000 });
const pool = poolFor(history, []);
const texts = pool.list.map((c) => { pageText(c as any); return c.text; });
for (const t of texts) { t.shownWords; t.hostLower; }
function median(xs: number[]) { const s = [...xs].sort((a, b) => a - b); return s[s.length >> 1]!; }
function time(name: string, iters: number, fn: () => void) {
  for (let i = 0; i < 3; i++) fn();
  const samples: number[] = [];
  for (let r = 0; r < 7; r++) { const t = performance.now(); for (let i = 0; i < iters; i++) fn(); samples.push((performance.now() - t) / iters); }
  console.log(`${name.padEnd(36)} median ${median(samples).toFixed(4)} ms  min ${Math.min(...samples).toFixed(4)} ms`);
}
const q1 = parseQuery("react", ["react"]);
const q2 = parseQuery("react native perf", ["react", "native", "perf"]);
time("matchScore 5k, 'react'", 50, () => { for (const t of texts) matchScore(t, q1); });
time("matchScore 5k, 'react native perf'", 50, () => { for (const t of texts) matchScore(t, q2); });
time("matchScoreWord 5k, 'react'", 50, () => { for (const t of texts) matchScoreWord(t, q1); });
const table = bangTable(bangList);
time("findBang over bang list, 1 bang", 2000, () => findBang("!gh react hooks", table));
time("findBang over bang list, miss", 2000, () => findBang("react hooks", table));
