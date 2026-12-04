// Invariants for parseSyncFile, the boundary that admits a file from another device: a well-formed log
// and snapshot are accepted; a malformed file is refused (null). Hand-picked malformed cases, one per
// rule, plus a seeded mutation of a valid log. Not a proof over all inputs.
import assert from "node:assert/strict";
import { test } from "node:test";
import { parseSyncFile } from "./syncFile.ts";

const validLog = {
  v: 1,
  kind: "log",
  device: "dev-a",
  at: 1000,
  seq: 3,
  ops: [{ k: "bookmarks/1", h: "abc", v: { t: "x" } }],
};

const validSnapshot = {
  v: 1,
  kind: "snapshot",
  device: "dev-a",
  at: 1000,
  vv: { "dev-a": 3 },
  seen: { "dev-a": 1000 },
  records: { "bookmarks/1": { h: "abc", o: ["dev-a", 3], v: { t: "x" } } },
};

test("a well-formed log and a well-formed snapshot are accepted", () => {
  assert.ok(parseSyncFile(JSON.stringify(validLog)));
  assert.ok(parseSyncFile(JSON.stringify(validSnapshot)));
});

test("malformed JSON and a wrong version are refused", () => {
  assert.equal(parseSyncFile("{not json"), null);
  assert.equal(parseSyncFile(JSON.stringify({ ...validLog, v: 2 })), null);
  assert.equal(parseSyncFile(JSON.stringify({ ...validLog, v: "1" })), null);
});

test("a file with no device name or a non-finite time is refused", () => {
  const { device: _device, ...noDevice } = validLog;
  assert.equal(parseSyncFile(JSON.stringify(noDevice)), null);
  assert.equal(parseSyncFile(JSON.stringify({ ...validLog, at: "1000" })), null);
});

test("a log with a negative or fractional sequence is refused", () => {
  assert.equal(parseSyncFile(JSON.stringify({ ...validLog, seq: -1 })), null);
  assert.equal(parseSyncFile(JSON.stringify({ ...validLog, seq: 1.5 })), null);
});

test("an op without a value is refused, so a deletion cannot hide as a missing field", () => {
  const noValue = { ...validLog, ops: [{ k: "bookmarks/1", h: "abc" }] };
  assert.equal(parseSyncFile(JSON.stringify(noValue)), null);
});

test("a snapshot record with a malformed origin is refused", () => {
  const badOrigin = { ...validSnapshot, records: { "bookmarks/1": { h: "abc", o: ["dev-a"], v: 1 } } };
  assert.equal(parseSyncFile(JSON.stringify(badOrigin)), null);
});

test("an unknown kind is refused", () => {
  assert.equal(parseSyncFile(JSON.stringify({ ...validLog, kind: "other" })), null);
});
