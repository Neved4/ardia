// Invariants for compaction's retiredBy: only data the version vector covers is retired, and nothing
// inside the prune grace window is. Seeded property tests, not proofs.
import assert from "node:assert/strict";
import { test } from "node:test";
import { retiredBy } from "./compaction.ts";
import { covered } from "./applied.ts";

function rng(seed: number) {
  let s = seed >>> 0;
  const next = () => ((s = (Math.imul(s, 1664525) + 1013904223) >>> 0) / 4294967296);
  return { int: (n: number) => Math.floor(next() * n), pick: <T,>(l: readonly T[]): T => l[Math.floor(next() * l.length)]! };
}

const DEVICES = ["a", "b", "c"];
const GRACE = 60_000;
const NOW = 10_000_000;

function randomEntries(r: ReturnType<typeof rng>) {
  return Array.from({ length: 1 + r.int(12) }, (_, i) => {
    const kind = r.pick(["log", "log", "snapshot"] as const);
    const meta = {
      d: r.pick(DEVICES),
      k: kind,
      at: NOW - r.int(3 * GRACE),
      ...(kind === "log" ? { s: 1 + r.int(20) } : { vv: { a: r.int(20), b: r.int(20) } }),
    } as const;
    return [`f${i}`, meta] as [string, typeof meta];
  });
}

test("a retired log is always covered by the version vector", () => {
  for (let seed = 1; seed <= 300; seed++) {
    const r = rng(seed);
    const entries = randomEntries(r);
    const vv = { a: r.int(20), b: r.int(20), c: r.int(20) };
    const ids = retiredBy(entries, "none", vv, NOW, GRACE, "logs");
    for (const id of ids) {
      const f = entries.find(([fid]) => fid === id)![1] as { d: string; k: string; s?: number };
      assert.equal(f.k, "log");
      assert.ok(covered(vv, [f.d, f.s ?? Infinity]), `seed ${seed}: retired ${id} not covered`);
    }
  }
});

test("nothing inside the prune grace window is retired", () => {
  for (let seed = 1; seed <= 300; seed++) {
    const r = rng(seed);
    const entries = randomEntries(r);
    const vv = { a: 100, b: 100, c: 100 };
    for (const id of retiredBy(entries, "none", vv, NOW, GRACE, "logsAndSnapshots")) {
      const f = entries.find(([fid]) => fid === id)![1];
      assert.ok(NOW - f.at >= GRACE, `seed ${seed}: ${id} is inside grace`);
    }
  }
});

test("the snapshot being kept is never retired", () => {
  const entries: [string, any][] = [["keep", { d: "a", k: "snapshot", at: 0, vv: {} }]];
  assert.deepEqual(retiredBy(entries, "keep", { a: 1 }, NOW, GRACE, "logsAndSnapshots"), []);
});

test("an older snapshot is retired only when it is dominated by the vector", () => {
  const old = ["old", { d: "a", k: "snapshot", at: 0, vv: { a: 5 } }] as [string, any];
  assert.deepEqual(retiredBy([old], "keep", { a: 4 }, NOW, GRACE, "logsAndSnapshots"), []);
  assert.deepEqual(retiredBy([old], "keep", { a: 5 }, NOW, GRACE, "logsAndSnapshots"), ["old"]);
  assert.deepEqual(retiredBy([old], "keep", { a: 9 }, NOW, GRACE, "logs"), []);
});
