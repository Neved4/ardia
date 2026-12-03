import assert from "node:assert/strict";
import { test } from "node:test";
const { MEDIA_FAULT_REASONS, noteWebKitMediaFault, takeWebKitMediaFaultCounts, webKitMediaFaultsLine } = await import("./webkitMediaFaults.ts");

function rng(seed) {
  let s = seed >>> 0;
  const next = () => {
    s = (Math.imul(s, 1664525) + 1013904223) >>> 0;
    return s / 4294967296;
  };
  const int = (n) => Math.floor(next() * n);
  return { int, pick: (list) => list[int(list.length)] };
}

test("only known reasons are counted, and each take reports exactly what was noted since the last take (random sequences)", () => {
  const unknown = ["", "media_error", "eme_widevine_granted_extra", "PLAY_REJECTED_OTHER", "__proto__", "constructor"];
  for (let run = 0; run < 200; run++) {
    const r = rng(1000 + run);
    const expected = new Map();
    let muted = 0;
    let blocker = 0;
    const notes = 1 + r.int(60);
    for (let i = 0; i < notes; i++) {
      const reason = r.int(5) === 0 ? r.pick(unknown) : r.pick(MEDIA_FAULT_REASONS);
      const fault = { reason, muted: r.pick([true, false, undefined]), blockerActive: r.pick([true, false, undefined]) };
      noteWebKitMediaFault(fault);
      if (!MEDIA_FAULT_REASONS.includes(reason)) continue;
      expected.set(reason, (expected.get(reason) ?? 0) + 1);
      if (fault.muted === true) muted++;
      if (fault.blockerActive === true) blocker++;
    }
    const taken = takeWebKitMediaFaultCounts();
    for (const key of Object.keys(taken)) assert.ok(key.startsWith("webkit_fault"), `run ${run}: ${key}`);
    for (const reason of MEDIA_FAULT_REASONS) {
      assert.equal(taken[`webkit_fault_${reason}`], expected.get(reason), `run ${run}: ${reason}`);
    }
    assert.equal(taken.webkit_faults_muted, muted || undefined, `run ${run}: muted`);
    assert.equal(taken.webkit_faults_blocker_active, blocker || undefined, `run ${run}: blocker`);
    assert.deepEqual(takeWebKitMediaFaultCounts(), {}, `run ${run}: a second take is empty`);
  }
});

test("the session line keeps every fault noted, across takes", () => {
  const count = (line, label) => Number(new RegExp(`${label} (\\d+)`).exec(line)?.[1] ?? 0);
  const before = webKitMediaFaultsLine();
  takeWebKitMediaFaultCounts();
  noteWebKitMediaFault({ reason: "media_error_decode" });
  takeWebKitMediaFaultCounts();
  noteWebKitMediaFault({ reason: "media_error_decode", muted: true });
  noteWebKitMediaFault({ reason: "not_a_reason" });
  const after = webKitMediaFaultsLine();
  assert.equal(count(after, "media_error_decode") - count(before, "media_error_decode"), 2);
  assert.equal(count(after, "muted") - count(before, "muted"), 1);
  assert.doesNotMatch(after, /not_a_reason/);
});
