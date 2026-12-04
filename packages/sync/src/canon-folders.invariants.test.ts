// Invariants for canonical JSON and folder parent links: canonical() ignores key order and undefined
// fields, so equal records serialise the same; folderChildren never leaves a parent cycle, so every
// folder reaches a root. Seeded and boundary cases, not proofs.
import assert from "node:assert/strict";
import { test } from "node:test";
import { canonical } from "./canon.ts";
import { folderChildren } from "./folders.ts";

function rng(seed: number) {
  let s = seed >>> 0;
  const next = () => ((s = (Math.imul(s, 1664525) + 1013904223) >>> 0) / 4294967296);
  return { int: (n: number) => Math.floor(next() * n) };
}

function shuffled<T>(items: T[], r: ReturnType<typeof rng>): T[] {
  const out = [...items];
  for (let i = out.length - 1; i > 0; i--) {
    const j = r.int(i + 1);
    [out[i], out[j]] = [out[j]!, out[i]!];
  }
  return out;
}

test("canonical ignores key order and undefined fields, so equal records match", () => {
  for (let seed = 1; seed <= 200; seed++) {
    const r = rng(seed);
    const keys = ["a", "b", "c", "d", "e"];
    const base: Record<string, unknown> = {};
    for (const k of keys) base[k] = r.int(3) === 0 ? { x: r.int(9), y: [r.int(4), "s"] } : r.int(100);
    const reordered: Record<string, unknown> = {};
    for (const k of shuffled(keys, r)) reordered[k] = base[k];
    const withUndefined = { ...reordered, ghost: undefined };
    assert.equal(canonical(withUndefined), canonical(base), `seed ${seed}`);
  }
});

test("canonical keeps array order (it is meaningful), unlike object key order", () => {
  assert.notEqual(canonical([1, 2]), canonical([2, 1]));
  assert.equal(canonical({ b: 1, a: 2 }), canonical({ a: 2, b: 1 }));
});

test("folderChildren never leaves a folder whose parent chain loops", () => {
  for (let seed = 1; seed <= 200; seed++) {
    const r = rng(seed);
    const n = 2 + r.int(8);
    const keys = Array.from({ length: n }, (_, i) => `f${i}`);
    const parentOf = new Map<string, string>();
    for (const k of keys) parentOf.set(k, keys[r.int(n)]!);
    folderChildren(parentOf, keys, "ROOT");
    for (const k of keys) {
      let at = k;
      const seen = new Set<string>();
      while (parentOf.has(at)) {
        assert.ok(!seen.has(at), `seed ${seed}: a cycle remains at ${at}`);
        seen.add(at);
        at = parentOf.get(at)!;
      }
    }
  }
});

test("a folder that points at itself is re-rooted to the fallback", () => {
  const parentOf = new Map([["a", "a"]]);
  folderChildren(parentOf, ["a"], "ROOT");
  assert.equal(parentOf.get("a"), "ROOT");
});
