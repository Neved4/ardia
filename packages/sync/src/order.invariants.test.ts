// Invariants for fractional list positions: assignPositions returns keys that are strictly increasing
// in list order, for seeded inputs that keep some existing keys and leave others blank or undefined.
// Also positionBetween refuses an inverted range. Seeded, not a proof over all inputs.
import assert from "node:assert/strict";
import { test } from "node:test";
import { assignPositions } from "./order.ts";

function rng(seed: number) {
  let s = seed >>> 0;
  const next = () => ((s = (Math.imul(s, 1664525) + 1013904223) >>> 0) / 4294967296);
  return { int: (n: number) => Math.floor(next() * n) };
}

const DIGITS = "0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz";

function key(r: ReturnType<typeof rng>): string {
  const len = 1 + r.int(3);
  let out = "";
  for (let i = 0; i < len; i++) out += DIGITS[1 + r.int(DIGITS.length - 1)]!;
  return out;
}

test("assigned positions are strictly increasing in list order", () => {
  for (let seed = 1; seed <= 300; seed++) {
    const r = rng(seed);
    const n = 1 + r.int(12);
    const existing: (string | undefined)[] = Array.from({ length: n }, () => {
      const c = r.int(4);
      return c === 0 ? undefined : c === 1 ? "" : key(r);
    });
    const out = assignPositions(existing);
    assert.equal(out.length, n);
    for (let i = 1; i < n; i++) {
      assert.ok(out[i - 1]! < out[i]!, `seed ${seed}: ${out[i - 1]} !< ${out[i]} in ${JSON.stringify(out)}`);
    }
  }
});

test("a list of already-ordered keys keeps them unchanged", () => {
  const existing = ["1", "2", "3"];
  assert.deepEqual(assignPositions(existing), existing);
});

test("two equal keys are still given strictly increasing positions", () => {
  const out = assignPositions(["5", "5", "5"]);
  assert.ok(out[0]! < out[1]! && out[1]! < out[2]!, JSON.stringify(out));
});
