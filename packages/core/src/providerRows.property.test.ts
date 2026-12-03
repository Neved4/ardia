import assert from "node:assert/strict";
import { test } from "node:test";
import { pageKey } from "./pageText.ts";
import { fillProviderTemplate, matchProviderRows, parseProviderReply, PROVIDER_LIMITS, providerText, providerUrl, safeProviderRows, type ProviderRowInput } from "./providerRows.ts";

function rng(seed: number) {
  let s = seed >>> 0;
  const next = () => ((s = (Math.imul(s, 1664525) + 1013904223) >>> 0) / 4294967296);
  const int = (n: number) => Math.floor(next() * n);
  return { int, pick: <T,>(l: readonly T[]): T => l[int(l.length)]! };
}

const TEXT_ALPHABET = ["a", "B", " ", "  ", "\t", "\n", " ", "​", "‮", "﻿", "\u007f", "é", "😀", "́", "…", "x", "y", "{query}", "%"];
const randomText = (r: ReturnType<typeof rng>, max: number) => Array.from({ length: r.int(max) }, () => r.pick(TEXT_ALPHABET)).join("");
const codePoints = (s: string) => Array.from(s).length;

test("providerText returns at most max characters, with single spaces and no outer whitespace", () => {
  let truncated = 0;
  for (let seed = 1; seed <= 200; seed++) {
    const r = rng(seed);
    for (let i = 0; i < 60; i++) {
      const max = r.pick([1, 2, 5, 12, 60, 120]);
      const out = providerText(randomText(r, 80), max);
      assert.ok(codePoints(out) <= max, `seed ${seed}: ${JSON.stringify(out)} exceeds ${max}`);
      assert.equal(out, out.trim(), `seed ${seed}`);
      assert.ok(!/\s{2}/.test(out), `seed ${seed}: ${JSON.stringify(out)}`);
      if (out.endsWith("…")) truncated++;
    }
  }
  assert.ok(truncated > 100, `only ${truncated} truncations were exercised`);
});

test("providerText replaces every format character with a space", { todo: "@Neved4 until 2027-03-31: HIDDEN covers only part of the Unicode format category (Cf); U+E0041 (tag character) and U+180E survive; repro: providerText('a\\u{E0041}b', 60) keeps U+E0041" }, () => {
  for (const text of ["a\u{E0041}b", "a᠎b"]) {
    assert.doesNotMatch(providerText(text, 60), /\p{Cf}/u, JSON.stringify(text));
  }
});

test("safeProviderRows returns at most the limit, only http or https URLs, and no repeated page", () => {
  let rows = 0;
  for (let seed = 1; seed <= 200; seed++) {
    const r = rng(seed);
    const input: unknown[] = Array.from({ length: r.int(40) }, () => {
      const url = r.pick(["https://a.example/x", "https://A.example/x", "http://b.example/", "javascript:alert(1)", "https://c.example/ spaced", "ftp://d.example/", "https://e.example/" + randomText(r, 6), "", 5, null]);
      return { title: randomText(r, 30), url, subtitle: r.pick([randomText(r, 30), undefined, 3]), icon: r.pick([null, undefined, "https://i.example/a.png", "data:image/png;base64,AAAA", "javascript:0"]) };
    });
    const limit = r.pick([1, 3, 20]);
    const out = safeProviderRows({ id: "p", title: randomText(r, 70) }, input, limit);
    assert.ok(out.length <= limit, `seed ${seed}`);
    const keys = out.map((row) => pageKey(row.url));
    assert.equal(new Set(keys).size, keys.length, `seed ${seed}`);
    for (const row of out) assert.equal(providerUrl(row.url), row.url, `seed ${seed}`);
    rows += out.length;
  }
  assert.ok(rows > 100, `only ${rows} rows were produced`);
});

test("fillProviderTemplate returns an http or https URL with the encoded query in each slot", () => {
  const templates = ["https://s.example/?q={query}", "https://s.example/{query}/{query}", "http://localhost:8080/?q={query}", "ftp://x.example/{query}", "https://s.example/", "https://{query}.example/"];
  let filled = 0;
  for (let seed = 1; seed <= 100; seed++) {
    const r = rng(seed);
    for (let i = 0; i < 30; i++) {
      const template = r.pick(templates);
      const query = randomText(r, 12);
      const out = fillProviderTemplate(template, query);
      if (out === null) continue;
      filled++;
      assert.ok(/^https?:\/\//i.test(out), `${template} -> ${out}`);
      assert.ok(!out.includes("{query}"), out);
      if (template.includes("{query}")) assert.ok(out.includes(encodeURIComponent(query.trim())), `${template} -> ${out}`);
    }
  }
  assert.ok(filled > 50, `only ${filled} templates were filled`);
  assert.equal(fillProviderTemplate("https://s.example/?q={query}", "   "), null);
});

test("matchProviderRows returns only input rows, each holding every query token", () => {
  const pool: ProviderRowInput[] = [
    { title: "Rust Book", url: "https://doc.example/rust", subtitle: "The language" },
    { title: "Rustaceans", url: "https://r.example/", subtitle: "community" },
    { title: "Go", url: "https://go.example/x" },
    { title: "Trust & safety", url: "https://t.example/a?b=rust" },
    { title: "", url: "https://e.example/", subtitle: "rust" },
  ];
  const words = ["rust", "go", "book", "safety", "x", "Rust", "  ", "community", "nomatch", "t", "\t"];
  let matched = 0;
  for (let seed = 1; seed <= 100; seed++) {
    const r = rng(seed);
    const text = Array.from({ length: r.int(4) }, () => r.pick(words)).join(r.pick([" ", "\t", "  "]));
    const out = matchProviderRows(pool, text);
    const tokens = text.trim().toLowerCase().split(/\s+/).filter(Boolean);
    for (const row of out) {
      assert.ok(pool.includes(row), `seed ${seed}`);
      if (!tokens.length) continue;
      const haystack = `${(row.title ?? "").toLowerCase()} ${(row.subtitle ?? "").toLowerCase()} ${(row.url ?? "").toLowerCase()}`;
      for (const t of tokens) assert.ok(haystack.includes(t), `seed ${seed}: ${t} not in ${haystack}`);
    }
    if (tokens.length) matched += out.length;
    if (!tokens.length) assert.equal(out.length, pool.length);
  }
  assert.ok(matched > 50, `only ${matched} matches were checked`);
});

test("parseProviderReply returns only http or https row URLs", { todo: "@Neved4 until 2027-03-31: a reply's urls[i] is used without providerUrl, so a javascript: URL becomes a row; repro: parseProviderReply(['q', ['t'], [], ['javascript:alert(1)']])" }, () => {
  const rows = parseProviderReply(["q", ["t"], [], ["javascript:alert(1)"]]);
  for (const row of rows) assert.equal(providerUrl(row.url), row.url, JSON.stringify(row));
});

test("parseProviderReply returns only http or https row URLs for the object form", { todo: "@Neved4 until 2027-03-31: the object form keeps any row with a url, so a file: URL is returned; repro: parseProviderReply([{ title: 't', url: 'file:///etc/hosts' }])" }, () => {
  const rows = parseProviderReply([{ title: "t", url: "file:///etc/hosts" }]);
  for (const row of rows) assert.equal(providerUrl(row.url), row.url, JSON.stringify(row));
});

test("safeProviderRows gives a fallback title that is well-formed UTF-16", { todo: "@Neved4 until 2027-03-31: the fallback title slices the URL by UTF-16 units and can end in a lone surrogate; repro: safeProviderRows({ id: 'p', title: 'P' }, [{ url: 'https://e.x/' + 'a'.repeat(107) + '😀' }])[0].title" }, () => {
  const [row] = safeProviderRows({ id: "p", title: "P" }, [{ url: `https://e.x/${"a".repeat(107)}😀` }]);
  assert.ok(row, "row was dropped");
  assert.doesNotMatch(row.title, /[\ud800-\udbff](?![\udc00-\udfff])|(?<![\ud800-\udbff])[\udc00-\udfff]/u);
});

test("PROVIDER_LIMITS.title bounds the title a row shows", () => {
  const long = "x".repeat(300);
  const [row] = safeProviderRows({ id: "p", title: "P" }, [{ title: long, url: "https://e.example/" }]);
  assert.ok(row);
  assert.ok(codePoints(row.title) <= PROVIDER_LIMITS.title);
});
