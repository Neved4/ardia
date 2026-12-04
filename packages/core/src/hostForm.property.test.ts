import assert from "node:assert/strict";
import { test } from "node:test";
import { fixupUrl } from "./omnibox.ts";

function mulberry32(seed: number): () => number {
  let state = seed >>> 0;
  return () => {
    state = (state + 0x6d2b79f5) | 0;
    let t = Math.imul(state ^ (state >>> 15), 1 | state);
    t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t;
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
}

const pick = <T>(rand: () => number, items: readonly T[]): T => items[Math.floor(rand() * items.length)]!;
const digits = (rand: () => number, min: number, max: number) =>
  Array.from({ length: min + Math.floor(rand() * (max - min + 1)) }, () => pick(rand, "0123456789")).join("");

// Pinned: times and bare numbers are never hosts; a host with a port is a URL.
test("a digit pair or a bare number is never a URL", () => {
  for (const text of ["10:30", "3:2", "8080", "12:30pm", "ratio 3:2", "note: 5"]) {
    assert.equal(fixupUrl(text), null, text);
  }
});

test("a single-label host with a port navigates over http, and a dotted host with a port over https", () => {
  assert.equal(fixupUrl("myserver:8080"), "http://myserver:8080");
  assert.equal(fixupUrl("localhost:3000"), "http://localhost:3000");
  assert.equal(fixupUrl("foo.zzzz:8080"), "https://foo.zzzz:8080");
});

test("seeded: digits-colon-digits, with any digit count, are never a URL", () => {
  const rand = mulberry32(0x5eed31);
  for (let i = 0; i < 1000; i++) {
    const text = `${digits(rand, 1, 2)}:${digits(rand, 1, 2)}`;
    assert.equal(fixupUrl(text), null, text);
  }
});

test("seeded: a dotted host with a port is a URL, with the typed text kept", () => {
  const rand = mulberry32(0x5eed32);
  const labels = ["foo", "bar", "example", "münchen", "яндекс", "café"];
  const tlds = ["zzzz", "de", "рф", "fr"];
  for (let i = 0; i < 500; i++) {
    const host = `${pick(rand, labels)}.${pick(rand, tlds)}`;
    const port = digits(rand, 1, 4);
    const url = fixupUrl(`${host}:${port}`);
    assert.equal(url?.endsWith(`${host}:${port}`), true, JSON.stringify({ host, port, url }));
    assert.equal(url?.startsWith("https://"), true, JSON.stringify({ host, port, url }));
  }
});
