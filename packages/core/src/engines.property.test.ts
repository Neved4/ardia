import assert from "node:assert/strict";
import { test } from "node:test";
import { makeCustomEngine, validateEngine, type EngineInput, type SearchEngine } from "./engines.ts";

function rng(seed: number) {
  let s = seed >>> 0;
  const next = () => ((s = (Math.imul(s, 1664525) + 1013904223) >>> 0) / 4294967296);
  const int = (n: number) => Math.floor(next() * n);
  return { int, pick: <T,>(l: readonly T[]): T => l[int(l.length)]! };
}

const NAMES = ["Wiki", "  ", "", "Docs", " Search ", "x"];
const KEYWORDS = ["w", "W", " w ", "ddg", "DDG", "go", "a b", "", "\t", "g o", "x"];
const URLS = [
  "https://e.example/?q=%s",
  "http://e.example/%s",
  "  https://e.example/s?q=%s  ",
  "https://e.example/a b?q=%s",
  "https://e.example/?q=%s\n",
  "https://e.example/no-slot",
  "ftp://e.example/%s",
  "https://%s",
  "https:///%s",
  "https://e.example?x=%s#%s",
  "",
];

const ENGINES: SearchEngine[] = [
  { id: "e1", name: "Old", keyword: "w", url: "https://old.example/?q=%s" } as SearchEngine,
  { id: "e2", name: "Other", keyword: "ddg", url: "https://d.example/?q=%s" } as SearchEngine,
];

test("validateEngine returns null only for an engine that is named, keyworded, http(s) and has %s", () => {
  let accepted = 0;
  for (let seed = 1; seed <= 200; seed++) {
    const r = rng(seed);
    for (let i = 0; i < 40; i++) {
      const input: EngineInput = { name: r.pick(NAMES), keyword: r.pick(KEYWORDS), url: r.pick(URLS) };
      const ignoreId = r.int(2) ? "e1" : undefined;
      if (validateEngine(input, ENGINES, ignoreId) !== null) continue;
      accepted++;
      const saved = makeCustomEngine(input, "new");
      assert.ok(saved.name.length > 0, JSON.stringify(input));
      assert.ok(saved.keyword.length > 0 && !/\s/.test(saved.keyword), JSON.stringify(input));
      assert.match(saved.url, /^https?:\/\/[^/?#\s]+/i, JSON.stringify(input));
      assert.ok(saved.url.includes("%s"), JSON.stringify(input));
      assert.equal(saved.keyword, saved.keyword.toLowerCase(), JSON.stringify(input));
      assert.equal(validateEngine(input, ENGINES, ignoreId), null, "validation is deterministic");
    }
  }
  assert.ok(accepted > 20, `only ${accepted} engines were accepted`);
});

test("validateEngine rejects a keyword already used by another engine, ignoring case, but not by the engine being edited", () => {
  assert.match(validateEngine({ name: "n", keyword: "W", url: "https://n.example/%s" }, ENGINES, undefined) ?? "", /already used/);
  assert.equal(validateEngine({ name: "n", keyword: "W", url: "https://n.example/%s" }, ENGINES, "e1"), null);
  assert.equal(validateEngine({ name: "n", keyword: "x", url: "https://n.example/%s" }, ENGINES, undefined), null);
});

test("validateEngine accepts an engine URL only when it has no whitespace or control characters", { todo: "@Neved4 until 2027-03-31: only the authority is checked for whitespace, so a space or newline in the path is accepted. Repro: validateEngine({ name: 'x', keyword: 'x', url: 'https://x.example/a b?q=%s' }, []) returns null" }, () => {
  for (const url of ["https://x.example/a b?q=%s", "https://x.example/a\nb/%s"]) {
    assert.notEqual(validateEngine({ name: "x", keyword: "x", url }, []), null, JSON.stringify(url));
  }
});
