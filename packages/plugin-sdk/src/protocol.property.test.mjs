import { test } from "node:test";
import assert from "node:assert/strict";
import { HOST_METHODS, isHandlerRef, isSurfaceMessage } from "./protocol.ts";

const SAMPLES = [
  undefined, null, 0, 1, "", "x", true, [], ["__handler"], {}, { __handler: "a" }, { __handler: "a", x: 1 }, { __handler: 1 },
  { __handler: "" }, { x: "a" }, Object.create({ __handler: "a" }), { surface: "mount", surfaceId: "s" }, { surface: "unmount", surfaceId: "s" },
  { surface: "event", surfaceId: "s", handlerId: "h", args: [] }, { surface: "event", surfaceId: "s" }, { surface: "mount", surfaceId: 3 },
  { surface: "nope", surfaceId: "s" }, { surface: "unmount" },
];

test("isHandlerRef holds exactly for a plain object whose only own key is a string __handler", () => {
  for (const value of SAMPLES) {
    const plain = typeof value === "object" && value !== null && !Array.isArray(value);
    const want = plain && Object.keys(value).length === 1 && typeof value.__handler === "string";
    assert.equal(isHandlerRef(value), want, JSON.stringify(value));
  }
});

test("isSurfaceMessage accepts only the three surface kinds with a string surfaceId", () => {
  for (const value of SAMPLES) {
    const got = isSurfaceMessage(value);
    if (got) {
      assert.ok(["mount", "unmount", "event"].includes(value.surface), JSON.stringify(value));
      assert.equal(typeof value.surfaceId, "string", JSON.stringify(value));
    }
  }
  assert.equal(isSurfaceMessage({ surface: "mount", surfaceId: 3 }), false);
  assert.equal(isSurfaceMessage({ surface: "nope", surfaceId: "s" }), false);
  assert.equal(isSurfaceMessage(null), false);
});

test("isSurfaceMessage accepts only messages that carry the fields of their surface kind", { todo: "@Neved4 until 2027-03-31: the guard checks only surface and surfaceId, so a message missing viewId and kind, or handlerId and args, passes; repro: isSurfaceMessage({ surface: 'event', surfaceId: 's' }) returns true" }, () => {
  assert.equal(isSurfaceMessage({ surface: "event", surfaceId: "s" }), false);
  assert.equal(isSurfaceMessage({ surface: "mount", surfaceId: "s" }), false);
});

test("every host method name is distinct, so the dispatch table has one owner per name", () => {
  const names = Object.values(HOST_METHODS);
  assert.equal(new Set(names).size, names.length);
});
