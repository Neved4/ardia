const root = process.argv[2]!;
const cp = await import(`${root}/src/candidatePool.ts`);
const pt = await import(`${root}/src/pageText.ts`);
const now = Date.UTC(2026, 8, 24);
const mk = () => {
const history: any[] = [];
for (let i = 0; i < 5000; i++) history.push({ url: `https://react${i}.dev/docs/${i}`, title: `React native perf notes ${i}`, favicon: null, visits: 1 + (i % 5), lastVisit: now - i * 1000 });
const bookmarks: any[] = [];
for (let i = 0; i < 500; i++) bookmarks.push({ url: `https://bm${i}.example.org/page/${i}`, title: `Bookmark ${i} reading list`, folder: "x" });
return { tabs: [], history, bookmarks };
};
const med = (xs: number[]) => xs.sort((a, b) => a - b)[xs.length >> 1]!.toFixed(2);
const a: number[] = [], b: number[] = [];
for (let r = 0; r < 7; r++) {
  const s = mk();
  let t = performance.now();
  for (const row of [...s.history, ...s.bookmarks]) pt.pageText(row);
  a.push(performance.now() - t);
  t = performance.now();
  cp.prepareSuggestions(s, Infinity);
  b.push(performance.now() - t);
}
console.log({ pageTextAllRowsMs: med(a), prepareAfterPageTextMs: med(b) });
