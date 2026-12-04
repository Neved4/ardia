import assert from "node:assert/strict";
import { test } from "node:test";
import { buildSuggestions } from "./suggest.ts";

const now = Date.UTC(2026, 8, 24);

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

const firstItem = (typed: string) => buildSuggestions(typed, { tabs: [], history: [] }, { now }).items[0];

const TAILS = ["", "/privacy", "/a/b", "?q=1", "#top", "/x?y=z#w", "/", "?"];

function caseMix(rand: () => number, word: string): string {
  return Array.from(word, (c) => (rand() < 0.5 ? c.toUpperCase() : c.toLowerCase())).join("");
}

// Pinned: the typed Chromium settings address that must reach Chromium.
test("a typed chrome://settings address opens Chromium settings, path and query kept", () => {
  for (const [typed, expected] of [
    ["chrome://settings", "chrome://settings"],
    ["chrome://settings/privacy", "chrome://settings/privacy"],
  ] as const) {
    const first = firstItem(typed);
    assert.equal(first?.kind, "page", typed);
    assert.equal(first.url, expected, typed);
  }
});

test("seeded: a typed chrome://settings address keeps its path, query and fragment exactly", () => {
  const rand = mulberry32(0x5eed21);
  for (let i = 0; i < 500; i++) {
    const tail = pick(rand, TAILS);
    const typed = `${caseMix(rand, "chrome")}://${caseMix(rand, "settings")}${tail}`;
    const first = firstItem(typed);
    assert.equal(first?.kind, "page", typed);
    assert.equal(first.url, `chrome://settings${tail}`, typed);
  }
});

// Pinned: ardia://settings stays on Ardia's own settings route. The earlier
// version of this rule sent it to Chromium; b525a4d5d reversed that.
test("a typed ardia://settings address stays ardia://settings, not chrome://", () => {
  for (const typed of ["ardia://settings", "ardia://settings/privacy"]) {
    const first = firstItem(typed);
    assert.equal(first?.kind, "page", typed);
    assert.equal(first.url, typed, typed);
  }
});

test("seeded: a typed ardia://settings address never turns into a chrome:// address", () => {
  const rand = mulberry32(0x5eed22);
  for (let i = 0; i < 500; i++) {
    const typed = `ardia://settings${pick(rand, TAILS)}`;
    const first = firstItem(typed);
    assert.equal(first?.url.startsWith("chrome://"), false, JSON.stringify({ typed, url: first?.url }));
  }
});
