// Invariants for the HLC clock: ticks are strictly increasing and never fall behind an observed stamp.
// Seeded property tests with a controllable clock, not proofs.
import assert from "node:assert/strict";
import { test } from "node:test";
import { Clock, hlcWall, type HLC } from "./hlc.ts";

function rng(seed: number) {
  let s = seed >>> 0;
  const next = () => ((s = (Math.imul(s, 1664525) + 1013904223) >>> 0) / 4294967296);
  return { int: (n: number) => Math.floor(next() * n), next };
}

test("successive ticks are strictly increasing, even when the wall clock stands still or goes back", () => {
  for (let seed = 1; seed <= 200; seed++) {
    const r = rng(seed);
    let t = 1_000_000;
    const clock = new Clock("dev", null, () => t);
    let prev: HLC = "";
    for (let step = 0; step < 200; step++) {
      t += r.int(3) - 1; // forward, same, or back by one
      const h = clock.tick();
      if (prev) assert.ok(h > prev, `seed ${seed} step ${step}: ${h} is not after ${prev}`);
      prev = h;
    }
  }
});

test("a tick after observing a remote stamp is strictly after that stamp", () => {
  for (let seed = 1; seed <= 200; seed++) {
    const r = rng(seed);
    const local = new Clock("local", null, () => 500);
    const remoteWall = r.int(2000);
    const remote = new Clock("remote", null, () => remoteWall).tick();
    local.observe(remote);
    const next = local.tick();
    assert.ok(next > remote, `seed ${seed}: ${next} is not after ${remote}`);
    assert.ok(hlcWall(next) >= hlcWall(remote), `seed ${seed}`);
  }
});

test("observing an older stamp never moves the clock back", () => {
  const clock = new Clock("dev", null, () => 9000);
  const before = clock.tick();
  clock.observe(new Clock("other", null, () => 10).tick());
  assert.ok(clock.tick() > before);
});
