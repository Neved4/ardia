// Invariant: the cached prefix index (baseKeysWith) always equals a fresh scan of the base store,
// after any seeded sequence of putBase and dropBase, and visible() hides records whose value is null.
// Seeded random sequences, not a proof over all sequences.
import assert from "node:assert/strict";
import { test } from "node:test";
import { baseKeysWith, dropBase, putBase, visible, putRecord } from "./scopeKeys.ts";
import type { ScopeState } from "./scopeState.ts";

function rng(seed: number) {
  let s = seed >>> 0;
  const next = () => ((s = (Math.imul(s, 1664525) + 1013904223) >>> 0) / 4294967296);
  return { int: (n: number) => Math.floor(next() * n) };
}

const PREFIXES = ["a/", "a/b/", "c/"];
const KEYS = ["a/1", "a/2", "a/b/3", "c/4", "c/5", "d/6"];

const fresh = (): ScopeState => ({ records: {}, base: {}, unapplied: [], vv: {}, extra: {}, files: {} }) as unknown as ScopeState;

test("the cached prefix index always matches a fresh scan of the base store", () => {
  for (let seed = 1; seed <= 300; seed++) {
    const r = rng(seed);
    const state = fresh();
    for (let step = 0; step < 40; step++) {
      // Read a prefix first so its index is cached, then mutate.
      const prefix = PREFIXES[r.int(PREFIXES.length)]!;
      baseKeysWith(state, prefix);
      const key = KEYS[r.int(KEYS.length)]!;
      if (r.int(3) === 0) dropBase(state, key);
      else putBase(state, key, `"${step}"`);
      const cached = [...baseKeysWith(state, prefix)].sort();
      const scanned = Object.keys(state.base).filter((k) => k.startsWith(prefix)).sort();
      assert.deepEqual(cached, scanned, `seed ${seed} step ${step} prefix ${prefix}`);
    }
  }
});

test("visible() hides a record whose value is null and shows the others under the prefix", () => {
  const state = fresh();
  putRecord(state, "a/live", { v: 1 } as never);
  putRecord(state, "a/gone", { v: null } as never);
  putRecord(state, "c/other", { v: 2 } as never);
  const shown = [...visible(state, "a/").keys()].sort();
  assert.deepEqual(shown, ["a/live"]);
});
