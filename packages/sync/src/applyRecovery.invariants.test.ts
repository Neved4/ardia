// Invariant: crash recovery with no journalled batches for a prefix changes nothing. It returns the
// first extraction as-is and leaves the base store and the apply journal untouched. Checked on a
// seeded set of base stores. A narrow check; the cut-point search itself is not exercised here.
import assert from "node:assert/strict";
import { test } from "node:test";
import { recoverBatches } from "./applyRecovery.ts";
import type { ScopeState } from "./scopeState.ts";

function rng(seed: number) {
  let s = seed >>> 0;
  const next = () => ((s = (Math.imul(s, 1664525) + 1013904223) >>> 0) / 4294967296);
  return { int: (n: number) => Math.floor(next() * n) };
}

test("recovery with no journalled batches returns the extraction and changes nothing", async () => {
  for (let seed = 1; seed <= 100; seed++) {
    const r = rng(seed);
    const base: Record<string, string> = {};
    for (let k = 0; k < r.int(6); k++) base[`bookmarks/${k}`] = `"v${r.int(9)}"`;
    const state = { base: { ...base }, records: {}, vv: {}, extra: {}, files: {}, unapplied: [] } as unknown as ScopeState;
    const first = { values: new Map<string, unknown>(), ignore: undefined, json: undefined } as never;
    const before = JSON.stringify(state);
    const out = await recoverBatches(state, "bookmarks/", first, null, false);
    assert.equal(out, first, `seed ${seed}: extraction was replaced`);
    assert.equal(JSON.stringify(state), before, `seed ${seed}: state changed`);
  }
});
