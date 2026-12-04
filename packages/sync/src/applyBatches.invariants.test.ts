// Invariants for the write-ahead apply journal: a failed journal write leaves no batch behind,
// batch ids strictly increase, and the validator refuses malformed batches.
// Seeded property tests, not proofs.
import assert from "node:assert/strict";
import { test } from "node:test";
import { isApplyBatch, writeAhead } from "./applyBatches.ts";
import type { ScopeState } from "./scopeState.ts";

const fresh = () => ({ base: {}, vv: {}, files: {} }) as unknown as ScopeState;

test("a failed journal write leaves no batch behind to be applied later", async () => {
  for (let seed = 1; seed <= 50; seed++) {
    const state = fresh();
    state.base = { "p/a": "1" };
    const keys = ["p/a"];
    const result = await writeAhead(state, "p/", keys, 1000 + seed, {
      persistApplying: async () => {
        throw new Error("disk full");
      },
    });
    assert.equal(result.failed, true);
    assert.equal(result.batch, null);
    assert.equal(state.applying, undefined, `seed ${seed}: a batch survived the failed write`);
  }
});

test("a successful journal write records one batch and returns it", async () => {
  const state = fresh();
  state.base = { "p/a": "1" };
  const recorded: unknown[] = [];
  const result = await writeAhead(state, "p/", ["p/a"], 5000, {
    launch: "L",
    persistApplying: async (b) => {
      recorded.push(b);
    },
  });
  assert.equal(result.failed, false);
  assert.ok(result.batch);
  assert.equal(recorded.length, 1);
  assert.equal(state.applying?.length, 1);
});

test("batch ids strictly increase across successive journal writes", async () => {
  const state = fresh();
  state.base = { "p/a": "1", "p/b": "2" };
  const ids: number[] = [];
  for (let k = 0; k < 20; k++) {
    state.base[`p/x${k}`] = String(k);
    const r = await writeAhead(state, "p/", [`p/x${k}`], 1000, { persistApplying: async () => {} });
    if (r.batch) ids.push(r.batch.id);
  }
  for (let i = 1; i < ids.length; i++) assert.ok(ids[i]! > ids[i - 1]!, `${ids}`);
});

test("the validator refuses a batch with a non-finite id or a non-string prefix", () => {
  const good = { id: 1, p: "p/", l: "L", at: 1, k: {} };
  assert.equal(isApplyBatch(good), true);
  assert.equal(isApplyBatch({ ...good, id: Number.NaN }), false);
  assert.equal(isApplyBatch({ ...good, id: Infinity }), false);
  assert.equal(isApplyBatch({ ...good, p: 3 }), false);
  assert.equal(isApplyBatch({ ...good, k: [] }), false);
  assert.equal(isApplyBatch(null), false);
});
