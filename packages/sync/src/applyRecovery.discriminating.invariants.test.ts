// Discriminating invariant for crash recovery's cut-point search. The native store is re-read under each
// hypothesis (extractWith), and it reports the value the hypothesis predicts only when that value is
// "b". So only the cut that lands batch 1 (hypothesis 1) makes the native store agree with the journal.
// The search must pick that cut; restoring the first or the last cut would restore the wrong value.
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

test("the search restores the cut whose native value agrees with the journal (discriminating)", async () => {
  const state = {
    base: { "bookmarks/x": json("c") },
    records: {},
    vv: {},
    extra: {},
    files: {},
    unapplied: [],
    applying: journal(),
  } as unknown as ScopeState;
    const first = { values: new Map([["bookmarks/x", "b"]]) } as unknown as Extraction;
  // The native store is fixed at "b": every re-read reports "b", whatever the override was.
  const extractWith = async (_baseJson: (key: string) => string | undefined) =>
    ({ values: new Map([["bookmarks/x", "b"]]) }) as unknown as Extraction;
  const out = await recoverBatches(state, "bookmarks/", first, extractWith, false, { launch: "new-launch" });
  assert.ok(out, "recovery returned nothing");
  assert.equal(state.base["bookmarks/x"], json("b"), `restored to ${state.base["bookmarks/x"]}`);
});
