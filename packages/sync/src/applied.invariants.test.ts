// Invariants for applied-state tracking: every marked sequence stays applied in any order,
// the vector never moves back, and a sequence never reads as applied unless it was marked.
// Seeded property tests, not proofs.
import assert from "node:assert/strict";
import { test } from "node:test";
import { isApplied, markApplied, raiseApplied } from "./applied.ts";
import type { ScopeState } from "./scopeState.ts";

function rng(seed: number) {
  let s = seed >>> 0;
  const next = () => ((s = (Math.imul(s, 1664525) + 1013904223) >>> 0) / 4294967296);
  return { int: (n: number) => Math.floor(next() * n), shuffle: <T,>(a: T[]) => { for (let i = a.length - 1; i > 0; i--) { const j = Math.floor(next() * (i + 1)); [a[i], a[j]] = [a[j]!, a[i]!]; } return a; } };
}

const empty = (): ScopeState => ({ vv: {}, extra: {} }) as unknown as ScopeState;

test("every marked sequence reads as applied, whatever the order it was marked in", () => {
  for (let seed = 1; seed <= 300; seed++) {
    const r = rng(seed);
    const seqs = Array.from({ length: 1 + r.int(40) }, (_, i) => i + 1);
    const state = empty();
    for (const seq of r.shuffle([...seqs])) markApplied(state, "dev", seq);
    for (const seq of seqs) assert.ok(isApplied(state, ["dev", seq]), `seed ${seed}: ${seq} lost`);
    assert.equal(state.vv.dev, seqs.length, `seed ${seed}: vector should reach the top`);
  }
});

test("a sequence that was never marked does not read as applied", () => {
  for (let seed = 1; seed <= 300; seed++) {
    const r = rng(seed);
    const state = empty();
    const marked = new Set<number>();
    for (let k = 0; k < 30; k++) {
      const seq = 1 + r.int(60);
      markApplied(state, "dev", seq);
      marked.add(seq);
    }
    for (let seq = 1; seq <= 60; seq++) {
      assert.equal(isApplied(state, ["dev", seq]), marked.has(seq) || seq <= (state.vv.dev ?? 0), `seed ${seed}: ${seq}`);
    }
  }
});

test("the version vector never moves back when a lower sequence is raised", () => {
  const state = empty();
  markApplied(state, "dev", 5);
  const before = state.vv.dev;
  raiseApplied(state, "dev", 2);
  assert.ok((state.vv.dev ?? 0) >= (before ?? 0));
});
