/// <reference types="node" />
// Invariants for the look budget's pure rules: how a sample is judged, when a
// measurement degrades the look, when a probe retries, and how stored state is
// read back. Seeded property tests, trajectory checks and a deterministic probe
// harness, not proofs.
import assert from "node:assert/strict";
import { test } from "node:test";
import {
  LOOK_BUDGET,
  createBudgetProbe,
  initialState,
  judge,
  mode,
  parseState,
  record,
  refresh,
  type BudgetState,
  type FrameSample,
  type ProbeAttempt,
  type SystemLook,
} from "./lookBudgetRules.ts";

function rng(seed: number) {
  let s = seed >>> 0;
  const next = () => ((s = (Math.imul(s, 1664525) + 1013904223) >>> 0) / 4294967296);
  const int = (n: number) => Math.floor(next() * n);
  const pick = <T,>(xs: readonly T[]): T => xs[int(xs.length)]!;
  return { next, int, pick };
}
type Rng = ReturnType<typeof rng>;

const DEADLINES = [1000 / 120, 1000 / 60, 1000 / 30, 33.3, 50];
const REFRESHES = [1000 / 60, 1000 / 120, 1000 / 30, 0, -1, Number.NaN];

function sampleOf(r: Rng): FrameSample {
  const frames = r.int(45);
  const sample: FrameSample = {
    totals: Array.from({ length: frames }, () => r.next() * 60),
    deadlines: Array.from({ length: frames }, () => r.pick(DEADLINES)),
  };
  if (r.next() < 0.7) sample.refreshMs = r.pick(REFRESHES);
  if (r.next() < 0.5) sample.windowMs = 500 + r.next() * 5500;
  if (r.next() < 0.5) sample.waits = Array.from({ length: frames + r.int(3) }, () => r.next() * 40);
  if (r.next() < 0.3) sample.foreignFrames = r.int(3);
  if (r.next() < 0.3) sample.droppedReports = r.int(3);
  if (r.next() < 0.4) sample.tickMs = r.next() * 30;
  if (r.next() < 0.4) sample.mainThreadMs = r.next() * 200;
  if (r.next() < 0.4) sample.sceneWorkerMs = r.next() * 100;
  return sample;
}

// 25 frames at 2 ms in a 3 s window: busy about 2%, keeps up. Conclusive and in budget.
const withinSample = (): FrameSample => ({ totals: Array(25).fill(2), deadlines: Array(25).fill(16.7), windowMs: 3000 });
// 25 frames at 100 ms in a 3 s window: busy about 83%. Conclusive and over budget.
const overSample = (): FrameSample => ({ totals: Array(25).fill(100), deadlines: Array(25).fill(16.7), windowMs: 3000 });

const WITHIN = () => judge(withinSample());
const OVER = () => judge(overSample());

const DAY = 24 * 60 * 60 * 1000;

// Starting states reached through record and refresh, so tests do not hand-build impossible states.
function startStates(): BudgetState[] {
  const fresh = initialState("v1");
  const pending = record(fresh, OVER(), 1);
  const degraded = record(pending, OVER(), 2);
  return [fresh, pending, degraded, record(fresh, WITHIN(), 1), refresh(degraded, "v2", 3)];
}

test("a conclusive over-budget judgement is never counted without the conclusive frame count it needs", () => {
  for (let seed = 1; seed <= 500; seed++) {
    const j = judge(sampleOf(rng(seed)));
    if (!j.conclusive) continue;
    assert.ok(
      j.frames >= LOOK_BUDGET.minFrames || (j.frames >= LOOK_BUDGET.fewestFramesWhenBusy && j.over),
      `seed ${seed}: conclusive with ${j.frames} frames and over=${j.over}`,
    );
  }
});

test("a judgement is over budget exactly when it is conclusive and busy above the limit or cannot keep up", () => {
  for (let seed = 1; seed <= 500; seed++) {
    const j = judge(sampleOf(rng(seed)));
    const expected = j.conclusive && (j.busyShare! > LOOK_BUDGET.maxBusyShare || j.keepsUp === false);
    assert.equal(j.over, expected, `seed ${seed}`);
  }
});

test("over-budget implies conclusive, and conclusive implies no foreign frames and no dropped reports", () => {
  for (let seed = 1; seed <= 500; seed++) {
    const j = judge(sampleOf(rng(seed)));
    if (j.over) assert.ok(j.conclusive, `seed ${seed}`);
    if (j.conclusive) {
      assert.equal(j.foreignFrames ?? 0, 0, `seed ${seed}`);
      assert.equal(j.droppedReports ?? 0, 0, `seed ${seed}`);
    }
  }
});

test("adding work to every frame never turns an over-budget judgement into an in-budget one", () => {
  for (let seed = 1; seed <= 500; seed++) {
    const r = rng(seed);
    const s = sampleOf(r);
    const more: FrameSample = { ...s, totals: s.totals.map((t) => t + r.next() * 50) };
    if (judge(s).over) assert.ok(judge(more).over, `seed ${seed}`);
  }
});

test("the missed share stays in [0, 1] and never more frames are stretched than were judged", () => {
  for (let seed = 1; seed <= 500; seed++) {
    const j = judge(sampleOf(rng(seed)));
    assert.ok(j.missedShare >= 0 && j.missedShare <= 1, `seed ${seed}: ${j.missedShare}`);
    assert.ok((j.stretched ?? 0) <= j.frames, `seed ${seed}`);
  }
});

test("an inconclusive judgement leaves the state exactly as it was", () => {
  const inconclusive = [
    judge({ totals: [1, 2], deadlines: [10, 10] }),
    judge({ ...overSample(), foreignFrames: 1 }),
    judge({ ...overSample(), droppedReports: 1 }),
  ];
  for (const j of inconclusive) assert.equal(j.conclusive, false);
  for (const s of startStates()) for (const j of inconclusive) assert.equal(record(s, j, 99), s);
});

test("a conclusive within-budget judgement records a pass from any state, with apply full", () => {
  for (const s of startStates()) {
    const next = record(s, WITHIN(), 42);
    assert.equal(next.verdict, "pass");
    assert.equal(next.apply, "full");
    assert.equal(next.pendingOver, false);
    assert.equal(next.measuredAt, 42);
  }
});

test("one over-budget measurement from a fresh state only arms the second check; it does not degrade", () => {
  const next = record(initialState("v1"), OVER(), 7);
  assert.equal(next.verdict, "unknown");
  assert.equal(next.apply, "full");
  assert.equal(next.pendingOver, true);
});

test("two over-budget measurements in a row degrade the look to the degraded build", () => {
  const next = record(record(initialState("v1"), OVER(), 7), OVER(), 8);
  assert.equal(next.verdict, "fail");
  assert.equal(next.apply, "degraded");
  assert.equal(next.pendingOver, false);
  assert.equal(next.measuredAt, 8);
});

test("an in-budget measurement between two over-budget ones prevents degrading", () => {
  const next = record(record(record(initialState("v1"), OVER(), 1), WITHIN(), 2), OVER(), 3);
  assert.notEqual(next.verdict, "fail");
  assert.equal(next.apply, "full");
});

test("along any sequence of measurements and refreshes, degraded implies fail, and pass implies full", () => {
  for (let seed = 1; seed <= 300; seed++) {
    const r = rng(seed);
    let state = initialState("v1");
    let version = "v1";
    let now = 1_000_000;
    for (let step = 0; step < 60; step++) {
      now += r.int(4) === 0 ? r.int(40 * DAY) : r.int(5000);
      if (r.next() < 0.2) {
        version = r.pick(["v1", "v2"]);
        state = refresh(state, version, now);
      } else {
        const kind = r.int(3);
        const sample = kind === 0 ? withinSample() : kind === 1 ? overSample() : sampleOf(r);
        state = record(state, judge(sample), now);
      }
      assert.ok(state.apply !== "degraded" || state.verdict === "fail", `seed ${seed} step ${step}: ${JSON.stringify(state)}`);
      assert.ok(state.verdict !== "pass" || state.apply === "full", `seed ${seed} step ${step}: ${JSON.stringify(state)}`);
      assert.equal(state.version, version, `seed ${seed} step ${step}`);
    }
  }
});

test("a version change re-arms a passing look and restores a degraded one to full", () => {
  const passed = record(initialState("v1"), WITHIN(), 1);
  const rearmed = refresh(passed, "v2", 2);
  assert.equal(rearmed.verdict, "unknown");
  assert.equal(rearmed.apply, "full");
  assert.equal(rearmed.version, "v2");

  const degraded = record(record(initialState("v1"), OVER(), 1), OVER(), 2);
  const restored = refresh(degraded, "v2", 3);
  assert.equal(restored.apply, "full");
  assert.equal(restored.version, "v2");
});

test("for an unchanged version, refresh changes nothing until a degraded look has waited out the retry interval", () => {
  const degraded = record(record(initialState("v1"), OVER(), 1_000), OVER(), 2_000);
  const measuredAt = degraded.measuredAt!;
  for (const now of [measuredAt, measuredAt + LOOK_BUDGET.retryAfterMs - 1]) {
    assert.equal(refresh(degraded, "v1", now), degraded, `now ${now}`);
  }
  const after = refresh(degraded, "v1", measuredAt + LOOK_BUDGET.retryAfterMs);
  assert.equal(after.apply, "full");
  assert.equal(after.version, "v1");
  for (const s of startStates().filter((x) => x.apply === "full")) {
    assert.equal(refresh(s, s.version, measuredAt + 10 * LOOK_BUDGET.retryAfterMs), s);
  }
});

test("refresh of no stored state starts from the initial state for the given version", () => {
  assert.deepEqual(refresh(null, "v9", 123), initialState("v9"));
});

test("mode is degraded whatever the system asks for, and otherwise follows the two system flags", () => {
  const flags = [false, true];
  for (const reduceMotion of flags) {
    for (const reduceTransparency of flags) {
      const system: SystemLook = { reduceMotion, reduceTransparency };
      assert.equal(mode("degraded", system), "neither");
      const expected = reduceMotion && reduceTransparency ? "neither" : reduceTransparency ? "no_blur" : reduceMotion ? "no_motion" : "full";
      assert.equal(mode("full", system), expected);
    }
  }
});

test("stored state reads back to the same state it was written from, along a trajectory", () => {
  for (let seed = 1; seed <= 100; seed++) {
    const r = rng(seed);
    let state = initialState("v1");
    for (let step = 0; step < 20; step++) {
      state = record(state, judge(sampleOf(r)), 1_000 + step);
      assert.deepEqual(parseState(JSON.stringify(state)), state, `seed ${seed} step ${step}`);
    }
  }
});

test("stored state with an unknown apply, verdict or version type, or no valid JSON, is refused without throwing", () => {
  const base = { version: "v", verdict: "pass", apply: "full", measuredAt: null, pendingOver: false, last: null };
  const bad = [
    null,
    undefined,
    "",
    "not json",
    "null",
    "[]",
    "{}",
    JSON.stringify({ ...base, apply: "fast" }),
    JSON.stringify({ ...base, verdict: "maybe" }),
    JSON.stringify({ ...base, version: 3 }),
    JSON.stringify({ ...base, apply: undefined }),
  ];
  for (const text of bad) assert.equal(parseState(text as string | null | undefined), null, `input ${JSON.stringify(text)}`);
});

test("stored state drops fields it does not know and keeps the ones it does", () => {
  const state = record(initialState("v1"), OVER(), 5);
  assert.deepEqual(parseState(JSON.stringify({ ...state, extra: 1 })), state);
});

// Deterministic probe harness: samples are resolved by the test, timers are fired by the test.
function harness() {
  const timers: { run: () => void; millis: number; cancelled: boolean; fired: boolean }[] = [];
  const sampleCalls: number[] = [];
  const inFlight: ((sample: FrameSample | null) => void)[] = [];
  const recorded: { sample: FrameSample; attempt: ProbeAttempt }[] = [];
  const counts = { cancelled: 0 };
  const probe = createBudgetProbe({
    sample: (millis) => {
      sampleCalls.push(millis);
      return new Promise<FrameSample | null>((resolve) => inFlight.push(resolve));
    },
    cancelSample: () => {
      counts.cancelled++;
    },
    schedule: (run, millis) => {
      const timer = { run, millis, cancelled: false, fired: false };
      timers.push(timer);
      return () => {
        timer.cancelled = true;
      };
    },
    record: (sample, attempt) => {
      recorded.push({ sample, attempt });
    },
  });
  const live = () => timers.filter((t) => !t.cancelled && !t.fired);
  const fireNext = () => {
    const [timer] = live();
    assert.ok(timer, "a live timer");
    timer.fired = true;
    timer.run();
    return timer;
  };
  const flush = () => new Promise<void>((resolve) => setImmediate(() => resolve()));
  return { probe, timers, live, fireNext, sampleCalls, inFlight, recorded, counts, flush };
}

test("a measurement is armed only while idle and wanted, and re-arming cancels the earlier timer", () => {
  const h = harness();
  h.probe.update(false, true);
  assert.equal(h.live().length, 0, "not idle");
  h.probe.update(true, false);
  assert.equal(h.live().length, 0, "not wanted");
  h.probe.update(true, true);
  assert.equal(h.live().length, 1);
  assert.equal(h.live()[0]!.millis, LOOK_BUDGET.skipAfterShownMs);
  h.probe.update(true, true);
  assert.equal(h.timers[0]!.cancelled, true);
  assert.equal(h.live().length, 1);
});

test("at most one sample is in flight, re-arming cancels it, and its late result is discarded", async () => {
  const h = harness();
  h.probe.update(true, true);
  h.fireNext();
  assert.deepEqual(h.sampleCalls, [LOOK_BUDGET.sampleMs]);
  h.probe.update(true, true);
  assert.equal(h.counts.cancelled, 1);
  h.fireNext();
  assert.equal(h.sampleCalls.length, 2);
  h.inFlight[0]!(withinSample());
  await h.flush();
  assert.equal(h.recorded.length, 0, "the cancelled sample must not be recorded");
  h.inFlight[1]!(withinSample());
  await h.flush();
  assert.equal(h.recorded.length, 1);
});

test("a clean sample is recorded once, and no later measurement is armed", async () => {
  const h = harness();
  h.probe.update(true, true);
  h.fireNext();
  h.inFlight[0]!(withinSample());
  await h.flush();
  assert.equal(h.recorded.length, 1);
  assert.deepEqual(h.recorded[0]!.attempt, { tries: 1, retrying: false });
  assert.equal(h.probe.measured, true);
  h.probe.update(true, true);
  assert.equal(h.live().length, 0);
});

test("a sample with foreign frames is retried after a quiet second, at most triesPerShow times in all", async () => {
  const h = harness();
  h.probe.update(true, true);
  const foreign = { ...withinSample(), foreignFrames: 1 };
  for (let k = 1; k <= LOOK_BUDGET.triesPerShow; k++) {
    const [timer] = h.live();
    assert.ok(timer, `try ${k} is armed`);
    assert.equal(timer.millis, k === 1 ? LOOK_BUDGET.skipAfterShownMs : LOOK_BUDGET.quietBeforeRetryMs, `try ${k} delay`);
    h.fireNext();
    h.inFlight[k - 1]!(foreign);
    await h.flush();
    assert.deepEqual(h.recorded[k - 1]!.attempt, { tries: k, retrying: k < LOOK_BUDGET.triesPerShow });
  }
  assert.equal(h.live().length, 0);
  assert.equal(h.recorded.length, LOOK_BUDGET.triesPerShow);
  assert.equal(h.probe.measured, true);
});

test("a null sample records nothing and arms no retry", async () => {
  const h = harness();
  h.probe.update(true, true);
  h.fireNext();
  h.inFlight[0]!(null);
  await h.flush();
  assert.equal(h.recorded.length, 0);
  assert.equal(h.live().length, 0);
  assert.equal(h.probe.measured, false);
});
