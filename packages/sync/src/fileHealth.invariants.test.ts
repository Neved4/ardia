// Invariants for file health: an unreadable file is set aside only after it has been unreadable
// for longer than the give-up window; a file that reads again is never set aside; and a set-aside
// file keeps the pull from settling. Seeded property tests, not proofs.
import assert from "node:assert/strict";
import { test } from "node:test";
import { noteFileHealth, pullSettled } from "./fileHealth.ts";
import type { ScopeState } from "./scopeState.ts";

const GIVE_UP = 86_400_000;

function rng(seed: number) {
  let s = seed >>> 0;
  const next = () => ((s = (Math.imul(s, 1664525) + 1013904223) >>> 0) / 4294967296);
  return { int: (n: number) => Math.floor(next() * n) };
}

const fresh = () => ({ files: {}, damaged: {}, pending: 0 }) as unknown as ScopeState;

test("an unreadable file is set aside only after longer than the give-up window", () => {
  for (let seed = 1; seed <= 200; seed++) {
    const r = rng(seed);
    const state = fresh();
    let now = 1_000_000;
    const first = now;
    const steps = 1 + r.int(8);
    for (let k = 0; k < steps; k++) {
      now += r.int(GIVE_UP / 2);
      noteFileHealth(state, { read: [], unreadable: ["x"], pending: [], present: new Set(["x"]) }, now, GIVE_UP);
      if (state.files.x?.k === "bad") {
        assert.ok(now - first > GIVE_UP, `seed ${seed}: set aside after ${now - first}ms`);
      }
    }
  }
});

test("a file that reads again is never set aside, and its damage record is cleared", () => {
  const state = fresh();
  noteFileHealth(state, { read: [], unreadable: ["x"], pending: [], present: new Set(["x"]) }, 1000, GIVE_UP);
  noteFileHealth(state, { read: ["x"], unreadable: [], pending: [], present: new Set(["x"]) }, 2000, GIVE_UP);
  assert.equal(state.damaged.x, undefined);
  assert.notEqual(state.files.x?.k, "bad");
});

test("a set-aside file keeps the pull from settling", () => {
  const state = fresh();
  noteFileHealth(state, { read: [], unreadable: ["x"], pending: [], present: new Set(["x"]) }, 0, 0);
  noteFileHealth(state, { read: [], unreadable: ["x"], pending: [], present: new Set(["x"]) }, GIVE_UP + 1, GIVE_UP);
  assert.equal(state.files.x?.k, "bad");
  assert.equal(pullSettled(state), false);
});
