const [basePath, newPath] = process.argv.slice(2);
const A = await import(`${basePath}/src/suggest.ts`);
const N = await import(`${newPath}/src/suggest.ts`);
let seed = 12345;
const rnd = () => { seed = (seed * 1103515245 + 12345) & 0x7fffffff; return seed / 0x7fffffff; };
const pick = <T,>(xs: T[]): T => xs[Math.floor(rnd() * xs.length)]!;
const words = ["react", "native", "perf", "docs", "github", "mail", "news", "bm", "tab", "x", "a", "dev", "notes"];
const now = Date.UTC(2026, 8, 24);
const cases = Number(process.env.CASES ?? 400);
let bad = 0, steps = 0;
for (let c = 0; c < cases; c++) {
  const n = 20 + Math.floor(rnd() * 400);
  const history = [] as any[];
  for (let i = 0; i < n; i++) {
    const w = pick(words) + i % 37;
    history.push({ url: `https://${pick(words)}${i}.${pick(["dev", "com", "org"])}/${w}/${i}`, title: `${pick(words)} ${w} ${pick(words)}`, favicon: null, visits: 1 + (i % 4), lastVisit: now - i * 1000 });
  }
  const tabs = [] as any[];
  for (let i = 0; i < Math.floor(rnd() * 20); i++) tabs.push({ id: `t${i}`, url: history[i % history.length].url, title: `T${i}`, favicon: null, ...(rnd() < 0.2 ? { customTitle: "custom" } : {}) });
  const bookmarks = [] as any[];
  for (let i = 0; i < Math.floor(rnd() * 15); i++) bookmarks.push({ url: history[(i * 7) % history.length].url, title: `bm ${pick(words)}`, folder: "f" });
  const source = { tabs, history, bookmarks };
  const q = Array.from({ length: 1 + Math.floor(rnd() * 4) }, () => pick(words)).join(" ");
  for (let i = 1; i <= q.length; i++) {
    const s = q.slice(0, i);
    const opts = { now, limit: 1 + Math.floor(rnd() * 10) };
    const a = JSON.stringify(A.buildSuggestions(s, source, opts));
    const b = JSON.stringify(N.buildSuggestions(s, source, opts));
    steps++;
    if (a !== b) { bad++; if (bad < 3) console.log("MISMATCH", JSON.stringify(s)); }
  }
}
console.log(`steps=${steps} mismatches=${bad}`);
