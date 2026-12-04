import assert from "node:assert/strict";
import { test } from "node:test";
import { register } from "node:module";

const resolver = `
import { existsSync } from "node:fs";
import { fileURLToPath } from "node:url";
export async function resolve(specifier, context, next) {
  if (/^\\.\\.?\\//.test(specifier) && context.parentURL && !/\\.[cm]?[jt]s$/.test(specifier)) {
    const candidate = new URL(specifier + ".ts", context.parentURL);
    if (existsSync(fileURLToPath(candidate))) return next(candidate.href, context);
  }
  return next(specifier, context);
}`;
register("data:text/javascript," + encodeURIComponent(resolver));

globalThis.__DEV__ = false;
const { applyHistoryChanges, historyApplyStats } = await import("./historyChanges.ts");

const seeded = (seed) => () => ((seed = (seed * 1103515245 + 12345) & 0x7fffffff) / 0x7fffffff);

const urlAt = (i) => `https://site${i}.example.com/page`;

function listOf(next, size) {
  const list = [];
  for (let i = 0; i < size; i++) {
    list.push({ url: urlAt(i), title: `t${i}`, favicon: null, visits: 1, lastVisit: 1_000_000 - i * 10, visitTimes: [1_000_000 - i * 10] });
  }
  return list;
}

test("an empty batch returns the list and builds no url index", () => {
  const next = seeded(20260402);
  for (let round = 0; round < 40; round++) {
    const list = listOf(next, 1 + Math.floor(next() * 500));
    const before = historyApplyStats.indexBuilds;
    const out = applyHistoryChanges(list, []);
    assert.equal(historyApplyStats.indexBuilds, before, `round ${round}: an empty batch built an index`);
    assert.deepEqual(out, list);
  }
});

test("a pinned empty batch on a 3-page list builds no index", () => {
  const list = listOf(seeded(7), 3);
  const before = historyApplyStats.indexBuilds;
  assert.deepEqual(applyHistoryChanges(list, []), list);
  assert.equal(historyApplyStats.indexBuilds, before);
});

test("visits keep urls unique and the list newest-first", () => {
  const next = seeded(20260403);
  for (let round = 0; round < 40; round++) {
    const list = listOf(next, 5 + Math.floor(next() * 200));
    const changes = [];
    for (let k = 0; k < 1 + Math.floor(next() * 8); k++) {
      const i = Math.floor(next() * list.length);
      changes.push({ kind: "visit", url: list[i].url, title: `v${k}`, at: 2_000_000 + round * 100 + k, visits: 2 });
    }
    const out = applyHistoryChanges(list, changes);
    const urls = out.map((h) => h.url);
    assert.equal(new Set(urls).size, urls.length, `round ${round}: duplicate url`);
    for (let i = 1; i < out.length; i++) {
      assert.ok(out[i - 1].lastVisit >= out[i].lastVisit, `round ${round}: not newest-first at ${i}`);
    }
  }
});
