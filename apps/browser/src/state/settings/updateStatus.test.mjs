import assert from "node:assert/strict";
import { test } from "node:test";
const { switchCheckLine, switchOutcome, updaterBusy } = await import("./updateStatus.ts");

const PHASES = ["waiting", "checking", "found", "upToDate", "newerThanLatest", "failed"];
const CHANNELS = ["stable", "nightly"];

function rng(seed) {
  let s = seed >>> 0;
  const next = () => {
    s = (Math.imul(s, 1664525) + 1013904223) >>> 0;
    return s / 4294967296;
  };
  return { int: (n) => Math.floor(next() * n), pick: (list) => list[Math.floor(next() * list.length)] };
}

test("every switch check phase says something once it is terminal, and the busy flag follows the wait", () => {
  for (let run = 0; run < 300; run++) {
    const r = rng(7 + run);
    const phase = r.pick(PHASES);
    const channel = r.pick(CHANNELS);
    const version = r.int(2) ? `${1 + r.int(9)}.${r.int(20)}.${r.int(30)}` : undefined;
    const state = {
      available: true,
      sessionInProgress: r.int(2) === 1,
      version: "2.0.0",
      displayVersion: r.int(2) ? "2.0.1" : undefined,
      switchCheck: { phase, channel, version },
    };
    const line = switchCheckLine(state, "Ardia");
    const outcome = switchOutcome(state.switchCheck);
    const busy = updaterBusy(state);
    const midway = phase === "waiting" || phase === "checking";
    assert.equal(busy, state.sessionInProgress || midway, `${phase}: busy`);
    assert.equal(outcome === null, midway, `${phase}: outcome`);
    assert.equal(line === null, false, `${phase}: a line for every phase`);
    if (midway) assert.match(line, /^Checking /, phase);
    if (phase === "found" && version) assert.ok(line.includes(version), `${phase}: names the version`);
    if (phase === "upToDate") assert.match(line, /up to date/, phase);
    if (phase === "failed") assert.match(line, /^Couldn't check/, phase);
    assert.equal(switchCheckLine({ available: false, switchCheck: state.switchCheck }, "Ardia"), null, "no line when not available");
  }
});
