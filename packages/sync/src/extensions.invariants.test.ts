// Invariants for extension keys and ids: only 32-letter ids in a-p are valid; a key built from a valid id
// carries that id back; the approval key and the state key for the same id never collide; and an
// invalid id is never accepted. Seeded and boundary cases, not proofs.
import assert from "node:assert/strict";
import { test } from "node:test";
import { extensionApprovalKey, extensionKey, isValidExtensionId } from "./extensions.ts";

const LETTERS = "abcdefghijklmnop";

function idFrom(seed: number): string {
  let out = "";
  let s = seed >>> 0;
  for (let i = 0; i < 32; i++) {
    s = (Math.imul(s, 1664525) + 1013904223) >>> 0;
    out += LETTERS[s % 16];
  }
  return out;
}

test("a 32-letter id in a-p is valid, across many seeded ids", () => {
  for (let seed = 1; seed <= 200; seed++) assert.equal(isValidExtensionId(idFrom(seed)), true, idFrom(seed));
});

test("ids outside the 32-letter a-p form are refused", () => {
  const id = idFrom(7);
  for (const bad of [id.slice(1), id + "a", id.toUpperCase(), id.slice(0, 31) + "q", id.slice(0, 31) + "1", "", "ext:" + id]) {
    assert.equal(isValidExtensionId(bad), false, JSON.stringify(bad));
  }
});

test("the state key and the approval key for one id never collide", () => {
  for (let seed = 1; seed <= 100; seed++) {
    const id = idFrom(seed);
    assert.notEqual(extensionKey(id), extensionApprovalKey(id), id);
  }
});

test("the keys start with their prefixes and contain the id", () => {
  const id = idFrom(3);
  assert.ok(extensionKey(id).startsWith("ext:"));
  assert.ok(extensionKey(id).endsWith(id));
  assert.ok(extensionApprovalKey(id).startsWith("ext:v:"));
  assert.ok(extensionApprovalKey(id).endsWith(id));
});
