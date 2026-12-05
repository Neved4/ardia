// Differential: HEAD build vs worktree build over random keystroke sequences. Not committed.
import assert from "node:assert/strict";
const NEW = process.argv[2]!;
const OLD = process.argv[3]!;
const cur = await import(`${NEW}/src/suggest.ts`);
const head = await import(`${OLD}/src/suggest.ts`);
const curBangs = await import(`${NEW}/src/bangs.ts`);
const curEng = await import(`${NEW}/src/engines.ts`);
const DAY = 86_400_000;
const NOW = Date.UTC(2026, 9, 6);
function rng(seed: number) {
  let s = seed >>> 0;
  const next = () => { s = (Math.imul(s, 1664525) + 1013904223) >>> 0; return s / 4294967296; };
  const int = (n: number) => Math.floor(next() * n);
  const pick = <T,>(list: readonly T[]): T => list[int(list.length)]!;
  return { next, int, pick };
}
type Rng = ReturnType<typeof rng>;
const HOSTS = ["github.com", "www.github.com", "news.ycombinator.com", "notion.so", "x.com", "en.wikipedia.org", "react.dev", "example.org", "a.b.co.uk", "localhost:3000", "xn--nxasmq6b.com", "Docs.Google.com"];
const WORDS = ["react", "native", "banana", "nano", "layout", "github", "news", "notion", "an", "na", "n", "net", "netflix", "nat", "xnatx", "pull", "issues", "perf", "Hermes", "Éclair", "naïve", "c++", "c+", "foo-bar", "a1", "9lives", "ok", "re\u00a0act", "tab\tbed"];
const TAILS = ["", "/", "?q=1", "#top", "/index.html", "?utm=a&b=c#x", "/react native", "/new tab/page", "#/app/one", "#/app/two", "/#!/route"];
function makeProfile(r: Rng, size: number) {
  const url = () => {
    const proto = r.int(12) ? "https" : "http";
    const path = Array.from({ length: r.int(4) }, () => r.pick(WORDS).toLowerCase()).join("/");
    return `${proto}://${r.pick(HOSTS)}/${path}${r.pick(TAILS)}`;
  };
  const title = () => (r.int(10) === 0 ? "" : Array.from({ length: 1 + r.int(6) }, () => r.pick(WORDS)).join(r.int(8) ? " " : "-"));
  const ties = r.int(2) === 0;
  const history = Array.from({ length: size }, () => ({
    url: url(), title: title(), favicon: r.int(3) ? `https://x/${r.int(9)}.ico` : null,
    visits: ties ? r.int(3) : r.int(5) ? 1 + r.int(40) : 0,
    lastVisit: ties ? NOW - r.int(3) * DAY : r.int(6) ? NOW - r.int(120 * DAY) : 0,
  }));
  const bookmarks = Array.from({ length: Math.floor(size / 4) }, () => {
    const h = r.int(2) && history.length ? r.pick(history) : null;
    return { url: h ? h.url : url(), title: h ? h.title : title(), favicon: null };
  });
  const tabs = Array.from({ length: Math.floor(size / 6) }, (_, i) => {
    const h = r.int(2) && history.length ? r.pick(history) : null;
    return { id: `t${i}`, url: r.int(15) ? (h ? (r.int(4) ? h.url : `${h.url}#${r.pick(WORDS)}`) : url()) : "", title: h && r.int(3) ? h.title : title(), customTitle: r.int(3) === 0 ? title() : null, favicon: null };
  });
  return { history, bookmarks, tabs };
}
const ACTIONS = [{ id: "new-tab", title: "New Tab", keywords: ["create"] }, { id: "settings", title: "Open Settings" }, { id: "net-tools", title: "Network Tools", hint: "⌘N", icon: "wifi" }, { id: "pin", title: "Pin Tab", keywords: ["keep"] }];
function sequence(r: Rng, p: ReturnType<typeof makeProfile>): string[] {
  const row = p.history.length ? r.pick(p.history) : { url: "https://github.com/", title: "GitHub" };
  const shown = row.url.replace(/^https?:\/\//, "");
  const named = p.tabs.filter((t) => t.customTitle);
  const renamed = named.length ? r.pick(named).customTitle! : r.pick(WORDS);
  const open = p.tabs.filter((t) => t.url);
  const tabUrl = open.length ? r.pick(open).url : r.pick(WORDS);
  const targets = [tabUrl, shown, shown.replace(/^www\./, ""), row.title, row.title.split(/\s+/).slice(0, 3).join(" "), r.pick(HOSTS), `${r.pick(WORDS)} ${r.pick(WORDS)}`, `${r.pick(WORDS)} ${r.pick(WORDS)} ${r.pick(WORDS)}`, r.pick(WORDS), `${r.pick(HOSTS)}/${r.pick(WORDS)}`, renamed, renamed];
  let target = r.pick(targets);
  if (r.int(5) === 0) target = target.toUpperCase();
  if (r.int(8) === 0) target = ` ${target} `;
  if (r.int(12) === 0) target = `?${target}`;
  if (r.int(12) === 0) target = `${r.pick(["yt", "gh", "g"])} ${target}`;
  if (r.int(8) === 0) target = r.int(2) ? `${r.pick(["!gh", "!W", "!nope", "!"])} ${target}` : `${target} ${r.pick(["!w", "!yt", "!", "!gh"])}`;
  const out: string[] = [];
  const upTo = Math.min(target.length, 4 + r.int(24));
  for (let i = 1; i <= upTo; i++) out.push(target.slice(0, i));
  for (let n = r.int(4); n > 0 && out.length; n--) {
    const last = out[out.length - 1]!;
    switch (r.int(4)) {
      case 0: out.push(last.slice(0, Math.max(0, last.length - 1 - r.int(3)))); break;
      case 1: out.push(last + r.pick(WORDS).slice(0, 1 + r.int(3))); break;
      case 2: out.push(r.pick(WORDS).slice(0, 1 + r.int(4))); break;
      default: out.push(last);
    }
  }
  return out;
}
const BANGS = curBangs.bangTable("gh git\tGitHub\tgithub.com/search?q={s}\nw wiki\tWikipedia\twikipedia.org/w/index.php?search={s}\nyt\tYouTube\twww.youtube.com/results?search_query={s}");
const ENGINE = curEng.BUILT_IN_ENGINES[0]!;
let steps = 0; let runs = 0; let nonEmpty = 0;
function compareRun(seed: number, size: number) {
  const r = rng(seed);
  const p = makeProfile(r, size);
  const scope = r.int(6) === 0 ? { kind: "site" as const, name: "GitHub", host: "github.com", url: "https://github.com/search?q=%s" } : null;
  const base: any = {
    now: NOW, limit: r.pick([8, 8, 8, 1, 3, 12]), engine: ENGINE,
    preference: r.int(4) ? "website" : "search", actions: ACTIONS,
    currentTabId: r.int(3) ? undefined : `t${r.int(Math.max(1, p.tabs.length))}`,
    currentUrl: r.int(3) ? undefined : (p.history[r.int(Math.max(1, p.history.length))]?.url ?? undefined),
    scope, preventInline: r.int(6) === 0, bangs: r.int(4) ? BANGS : null,
    switchToOpenTab: seed % 3 === 0, remotePending: seed % 4 === 1,
  };
  const other = makeProfile(rng(seed + 100_000), size);
  let source: any = p;
  const queries = [...sequence(r, p), ...sequence(r, p)].flatMap((q) => (r.int(5) === 0 ? [q, q] : [q]));
  for (const [i, q] of queries.entries()) {
    if (r.int(7) === 0 && p.history.length) { const h = r.pick(p.history); source = { ...source, history: [{ ...h, visits: h.visits + 1, lastVisit: NOW }, ...source.history.filter((x: any) => x !== h)] }; }
    if (r.int(9) === 0) source = { ...source, tabs: source.tabs.slice(r.int(3)) };
    if (r.int(10) === 0 && source.history.length) source = { ...source, history: source.history.filter((_: any, at: number) => at !== r.int(source.history.length)) };
    if (r.int(40) === 0) source = { ...source, history: [] };
    if (r.int(25) === 0) source = source === p ? other : p;
    if (r.int(13) === 0) cur.prepareSuggestions(source, Date.now() + 1);
    const options = { ...base, scope: scope, remote: r.int(3) ? [] : [`${q} one`, "two", q.toUpperCase(), `${q} three`, "four", "five"] };
    const want = head.buildSuggestions(q, source, options);
    const got = cur.buildSuggestions(q, source, options);
    assert.deepStrictEqual(got, want, `seed ${seed} size ${size} step ${i} query ${JSON.stringify(q)}`);
    steps++; if (want.items.length) nonEmpty++;
  }
  runs++;
}
let mismatches = 0;
const SEEDS = Number(process.env.SEEDS ?? 400);
for (let seed = 1; seed <= SEEDS; seed++) {
  try { compareRun(seed, 1 + (seed % 9) * 30); } catch (e) { mismatches++; console.log(String(e).slice(0, 600)); if (mismatches > 5) break; }
}
for (let seed = 9001; seed <= 9003; seed++) {
  try { compareRun(seed, 1200); } catch (e) { mismatches++; console.log(String(e).slice(0, 600)); }
}
console.log(JSON.stringify({ runs, steps, nonEmpty, mismatches }));
