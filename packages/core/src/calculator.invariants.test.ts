// Invariants for the omnibox calculator. Seeded property tests, not proofs.
import assert from "node:assert/strict";
import { test } from "node:test";
import { calculate, evaluate } from "./calculator.ts";

function rng(seed: number) {
  let s = seed >>> 0;
  const next = () => ((s = (Math.imul(s, 1664525) + 1013904223) >>> 0) / 4294967296);
  const int = (n: number) => Math.floor(next() * n);
  return { int, pick: <T,>(l: readonly T[]): T => l[int(l.length)]! };
}

const CHARS = "0123456789+-*/^()., %!e";

test("evaluate returns only finite numbers or null", () => {
  for (let seed = 1; seed <= 2000; seed++) {
    const r = rng(seed);
    const expr = Array.from({ length: 1 + r.int(20) }, () => r.pick([...CHARS])).join("");
    const value = evaluate(expr);
    if (value !== null) assert.ok(Number.isFinite(value), `${expr} -> ${value}`);
  }
});

test("calculate's display never shows a non-finite number", () => {
  for (let seed = 1; seed <= 2000; seed++) {
    const r = rng(seed);
    const expr = `${r.int(1000)}${r.pick(["+", "*", "/", "^"])}${r.int(1000)}`;
    const out = calculate(expr);
    if (out) {
      assert.ok(Number.isFinite(out.value), expr);
      assert.ok(!/NaN|Infinity/.test(out.display), `${expr} -> ${out.display}`);
    }
  }
});

test("calculate refuses an empty or over-long expression", () => {
  assert.equal(calculate(""), null);
  assert.equal(calculate("   "), null);
  assert.equal(calculate(`1+${"1".repeat(250)}`), null);
});

test("calculate refuses a date and a dotted version number", () => {
  assert.equal(calculate("2026-12-04"), null);
  assert.equal(calculate("1.2.3"), null);
});

test("a plain sum evaluates to its exact value", () => {
  assert.equal(calculate("2+3")?.value, 5);
  assert.equal(evaluate("2*(3+4)"), 14);
});
