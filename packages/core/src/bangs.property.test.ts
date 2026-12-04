import assert from "node:assert/strict";
import { test } from "node:test";
import { type Bang, type BangTable, fillBangTemplate, findBang } from "./bangs.ts";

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

function tableOf(bangs: readonly Bang[]): BangTable {
  const byTrigger = new Map(bangs.map((bang) => [bang.trigger, bang]));
  return { size: byTrigger.size, get: (trigger) => byTrigger.get(trigger.toLowerCase()) };
}

const SITES: readonly Bang[] = [
  { trigger: "gh", name: "GitHub", template: "https://github.com/search?q={searchTerms}", home: "https://github.com/" },
  { trigger: "w", name: "Wikipedia", template: "https://en.wikipedia.org/w/index.php?search={searchTerms}", home: "https://en.wikipedia.org/" },
  { trigger: "yt", name: "YouTube", template: "https://www.youtube.com/results?search_query={searchTerms}", home: "https://www.youtube.com/" },
  { trigger: "gp", name: "Path", template: "https://github.com/{searchTerms}", home: "https://github.com/" },
  { trigger: "rtfd", name: "Read the Docs", template: "https://{searchTerms}.rtfd.io/", home: "https://rtfd.io/" },
  { trigger: "hypestat", name: "hypestat", template: "https://www.{searchTerms}.hypestat.com/", home: "https://www.hypestat.com/" },
];
const table = tableOf(SITES);

const ORIGIN = /^([a-z][a-z0-9+.-]*):\/\/([^/?#\\]*)/i;
const origin = (url: string) => ORIGIN.exec(url)?.slice(1, 3).join("://") ?? "";

const ALPHABET = ["a", "b", "z", "0", "9", ".", "-", "/", "@", ":", "?", "#", "&", "=", "%", "\\", "!", " ", "é"];

function randomWord(rand: () => number, min: number, max: number): string {
  const length = min + Math.floor(rand() * (max - min + 1));
  return Array.from({ length }, () => pick(rand, ALPHABET)).join("");
}

// Pinned: the two inputs that reached a site outside the bang's own.
test("a '?' before a bang makes the whole text a plain search, even with a bang at the end", () => {
  assert.equal(findBang("?!gh react !w", table), null);
  assert.equal(findBang("?!yt cats", table), null);
});

test("a template whose host holds the terms can't send a query to another host", () => {
  assert.equal(findBang("!rtfd evil.example/", table), null);
  assert.equal(findBang("!hypestat @evil.example/", table), null);
});

test("seeded: text starting with '?' is never a bang, whatever follows", () => {
  const rand = mulberry32(0x5eed01);
  for (let i = 0; i < 500; i++) {
    const words = Array.from({ length: 1 + Math.floor(rand() * 4) }, () => (rand() < 0.5 ? `!${pick(rand, ["gh", "w", "yt", "gp", "rtfd"])}` : randomWord(rand, 1, 6)));
    const text = `?${words.join(" ")}`;
    assert.equal(findBang(text, table), null, JSON.stringify(text));
  }
});

test("seeded: no query, whatever its characters, makes a host-placeholder template match", () => {
  const rand = mulberry32(0x5eed02);
  for (let i = 0; i < 500; i++) {
    const query = randomWord(rand, 1, 12).replace(/\s+/g, "x") || "x";
    for (const trigger of ["rtfd", "hypestat"]) {
      assert.equal(findBang(`!${trigger} ${query}`, table), null, JSON.stringify(`!${trigger} ${query}`));
    }
  }
});

test("seeded: every bang match keeps the template's scheme, host and port", () => {
  const rand = mulberry32(0x5eed03);
  const triggers = ["gh", "w", "yt", "gp"];
  for (let i = 0; i < 1000; i++) {
    const trigger = pick(rand, triggers);
    const query = randomWord(rand, 1, 10);
    const text = rand() < 0.5 ? `!${trigger} ${query}` : `${query} !${trigger}`;
    const match = findBang(text, table);
    if (!match) continue;
    const bang = SITES.find((site) => site.trigger === match.bang.trigger)!;
    const url = fillBangTemplate(bang.template, match.query);
    assert.equal(origin(url), origin(bang.template), JSON.stringify({ text, url }));
  }
});
