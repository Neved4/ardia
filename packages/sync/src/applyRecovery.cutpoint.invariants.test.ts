// Invariant for crash recovery's cut-point search: given a journal of two batches on one key that moved
// "a" -> "b" then "b" -> "c", and a native value showing exactly the first step landed ("b"), recovery
// restores the key to "b": not "a" (it landed) and not "c" (the second step never landed). One crafted
// journal, not a proof over all journals.
import assert from "node:assert/strict";
import { test } from "node:test";
import { recoverBatches } from "./applyRecovery.ts";
import type { ApplyBatch, Extraction, ScopeState } from "./scopeState.ts";

const json = (s: string) => JSON.stringify(s);

function journal(): ApplyBatch[] {
  return [
    { id: 1, p: "bookmarks/", l: "old-launch", at: 1, ok: 1, k: { "bookmarks/x": [json("a"), json("b")] } },
    { id: 2, p: "bookmarks/", l: "old-launch", at: 2, k: { "bookmarks/x": [json("b"), json("c")] } },
  ];
}

test("the cut-point search restores the value that matches the landed step, not the first or last", async () => {
  const state = {
    base: { "bookmarks/x": json("c") },
    records: {},
    vv: {},
    extra: {},
    files: {},
    unapplied: [],
    applying: journal(),
  } as unknown as ScopeState;
  const first: Extraction = { values: new Map([["bookmarks/x", "b"]]), json: undefined } as unknown as Extraction;
  const out = await recoverBatches(state, "bookmarks/", first, null, false, { launch: "new-launch" });
  assert.ok(out, "recovery returned nothing");
  assert.equal(state.base["bookmarks/x"], json("b"), `restored to ${state.base["bookmarks/x"]}`);
});
