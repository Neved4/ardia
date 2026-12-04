import assert from "node:assert/strict";
import { test } from "node:test";
import { classifyPaste, fixupUrl } from "./omnibox.ts";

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

const LEAD = ["", " ", "\t", "\n", "\r", "\u0001", "\u001f", "\u007f", "  \n"];
const TAIL = ["a", "b", "/", "%0A", "(", ")", "1", " ", "'", "\"", ";", "=", "-", ".", "@", "#", "?", "x.example", "//x", "%20"];
const JS_SCHEME = /^(?:view-source:)?javascript:/i;
const isJavaScript = (url: string | null | undefined) => url != null && JS_SCHEME.test(url);

function caseMix(rand: () => number, word: string): string {
  return Array.from(word, (c) => (rand() < 0.5 ? c.toUpperCase() : c.toLowerCase())).join("");
}

function javascriptInput(rand: () => number): string {
  const lead = pick(rand, LEAD) + (rand() < 0.3 ? pick(rand, LEAD) : "");
  const viewSource = rand() < 0.3 ? `${caseMix(rand, "view-source")}:` : "";
  const body = caseMix(rand, "javascript");
  const tail = Array.from({ length: Math.floor(rand() * 6) }, () => pick(rand, TAIL)).join("");
  return `${lead}${viewSource}${body}:${tail}`;
}

// Pinned: the typed javascript URL that became a page navigation before the fix.
test("a javascript: URL pasted or typed is never a page to open", () => {
  for (const text of ["javascript://x%0Aalert(1)", "view-source:javascript:alert(1)", "\u0001 JaVaScRiPt:alert(1)"]) {
    assert.equal(isJavaScript(fixupUrl(text)), false, JSON.stringify(text));
    const action = classifyPaste(text);
    assert.equal(action?.kind === "go" && isJavaScript(action.url), false, JSON.stringify(text));
  }
});

test("seeded: no javascript: input reaches a navigation, under any case, lead-in or tail", () => {
  const rand = mulberry32(0x5eed11);
  for (let i = 0; i < 1000; i++) {
    const text = javascriptInput(rand);
    assert.equal(isJavaScript(fixupUrl(text)), false, JSON.stringify(text));
    const action = classifyPaste(text);
    assert.equal(action?.kind === "go" && isJavaScript(action.url), false, JSON.stringify({ text, action }));
  }
});
