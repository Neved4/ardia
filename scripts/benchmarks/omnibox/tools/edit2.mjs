import fs from "node:fs";
const f = "src/candidatePool.ts";
let s = fs.readFileSync(f, "utf8");
const must = (a, b) => { const n = s.split(a).length - 1; if (n !== 1) throw new Error(`expected 1 match, got ${n}: ${a.slice(0, 70)}`); s = s.replace(a, b); };
must(`type BookmarkBase = { list: Candidate[]; byKey: Map<string, Candidate>; byDocument: Map<string, Candidate>; cursor: number; done: boolean };`,
`// Rows are treated as immutable (pageText caches per row). Arrays are checked by length, so appending or
// removing rows rebuilds the index on the next call instead of serving a stale pool.
type BookmarkBase = { list: Candidate[]; byKey: Map<string, Candidate>; byDocument: Map<string, Candidate>; cursor: number; done: boolean; length: number };`);
must(`  historyCursor: number;
  bookmarkCursor: number;
  pool: Pool | null;
};`, `  historyLength: number;
  bookmarksLength: number;
  historyCursor: number;
  bookmarkCursor: number;
  pool: Pool | null;
};`);
must(`  if (!base) bases.set(bookmarks, (base = { list: [], byKey: new Map(), byDocument: new Map(), cursor: 0, done: false }));`,
`  if (!base || base.length !== bookmarks.length) bases.set(bookmarks, (base = { list: [], byKey: new Map(), byDocument: new Map(), cursor: 0, done: false, length: bookmarks.length }));`);
must(`  let b = byBookmarks.get(bookmarks);
  if (!b) byBookmarks.set(bookmarks, (b = { base: baseFor(bookmarks), history, list: [], byKey: new Map(), byDocument: new Map(), historyCursor: 0, bookmarkCursor: 0, pool: null }));`,
`  let b = byBookmarks.get(bookmarks);
  if (!b || b.historyLength !== history.length || b.bookmarksLength !== bookmarks.length) {
    byBookmarks.set(bookmarks, (b = { base: baseFor(bookmarks), history, historyLength: history.length, bookmarksLength: bookmarks.length, list: [], byKey: new Map(), byDocument: new Map(), historyCursor: 0, bookmarkCursor: 0, pool: null }));
  }`);
must(`const exactIndexes = new WeakMap<readonly { url: string }[], Map<string, { url: string }>>();

function exactRows<Row extends { url: string }>(rows: readonly Row[]): Map<string, Row> {
  let index = exactIndexes.get(rows) as Map<string, Row> | undefined;
  if (!index) {
    index = new Map();
    for (const row of rows) {
      const key = rootSlashed(row.url);
      if (!index.has(key)) index.set(key, row);
    }
    exactIndexes.set(rows, index);
  }
  return index;
}`,
`const exactIndexes = new WeakMap<readonly { url: string }[], { length: number; index: Map<string, { url: string }> }>();

function exactRows<Row extends { url: string }>(rows: readonly Row[]): Map<string, Row> {
  let entry = exactIndexes.get(rows);
  if (!entry || entry.length !== rows.length) {
    const index = new Map<string, Row>();
    for (const row of rows) {
      const key = rootSlashed(row.url);
      if (!index.has(key)) index.set(key, row);
    }
    entry = { length: rows.length, index };
    exactIndexes.set(rows, entry);
  }
  return entry.index as Map<string, Row>;
}`);
fs.writeFileSync(f, s);
