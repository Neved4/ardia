import assert from "node:assert/strict";
import { test } from "node:test";
import { isProviderKeyword, isRemoteEndpoint, providerConfigs, readProviderEntries, PROVIDER_CONFIG_LIMITS } from "./providerConfig.ts";

function rng(seed: number) {
  let s = seed >>> 0;
  const next = () => ((s = (Math.imul(s, 1664525) + 1013904223) >>> 0) / 4294967296);
  const int = (n: number) => Math.floor(next() * n);
  return { int, pick: <T,>(l: readonly T[]): T => l[int(l.length)]! };
}

const KEYWORD_ALPHABET = ["a", "B", "z", "9", "-", "_", " ", "\t", "/", "?", "#", ":", "@", ".", "!", "é", "😀", " ", " ", "﻿"];

const keywordSpec = (s: string) => {
  const count = Array.from(s).length;
  return count >= 1 && count <= 32 && !/[\s/?#:@.!]/u.test(s);
};

test("isProviderKeyword accepts exactly the 1 to 32 character keywords with no space or / ? # : @ . !", () => {
  for (let n = 0; n <= 3; n++) {
    const total = KEYWORD_ALPHABET.length ** n;
    for (let code = 0; code < total; code++) {
      let rest = code;
      const s = Array.from({ length: n }, () => {
        const c = KEYWORD_ALPHABET[rest % KEYWORD_ALPHABET.length]!;
        rest = Math.floor(rest / KEYWORD_ALPHABET.length);
        return c;
      }).join("");
      assert.equal(isProviderKeyword(s), keywordSpec(s), JSON.stringify(s));
    }
  }
  let hits = 0;
  for (let seed = 1; seed <= 200; seed++) {
    const r = rng(seed);
    for (let i = 0; i < 100; i++) {
      const s = Array.from({ length: r.int(45) }, () => r.pick(KEYWORD_ALPHABET)).join("");
      assert.equal(isProviderKeyword(s), keywordSpec(s), JSON.stringify(s));
      if (keywordSpec(s)) hits++;
    }
  }
  assert.ok(hits > 100, `only ${hits} accepted keywords were compared`);
  assert.equal(isProviderKeyword("a".repeat(32)), true);
  assert.equal(isProviderKeyword("a".repeat(33)), false);
  assert.equal(isProviderKeyword("😀".repeat(32)), true);
  assert.equal(isProviderKeyword("😀".repeat(33)), false);
  assert.equal(isProviderKeyword(undefined), false);
  assert.equal(isProviderKeyword(7), false);
});

const KEYWORD_POOL = ["go", "Go", "GO", "g", "gh", "gH", "ddg", "DDG", "wiki", "w", "x"];
const URL_POOL = ["https://example.com/?q={query}", "https://example.com/", "https://example.org/search?q={query}", "https://example.net/{query}"];
const SUGGEST_POOL = ["https://suggest.example.com/?q={query}", "http://localhost:9/?q={query}", "https://ex.com/s"];
const TITLE_POOL = ["Go", "Search", "a".repeat(60), "a".repeat(61), " ", "", "😀".repeat(31), "x"];

function randomEntry(r: ReturnType<typeof rng>): unknown {
  const e: Record<string, unknown> = {};
  if (r.int(2)) e.keyword = r.pick([...KEYWORD_POOL, "a b", "bad/key", "", 5, null]);
  if (r.int(3)) e.title = r.pick(TITLE_POOL);
  if (r.int(3) === 0) e.global = r.pick([true, false, "yes"]);
  if (r.int(2)) e.url = r.pick(URL_POOL);
  if (r.int(3) === 0) e.suggest = r.pick(SUGGEST_POOL);
  if (r.int(2) || (e.url === undefined && e.suggest === undefined)) {
    e.rows = Array.from({ length: r.int(12) === 0 ? 210 : r.int(4) }, (_, i) => ({ title: `row${i}`, url: `https://r.example/${i}` }));
  }
  return e;
}

function accepted(seed: number, count: number) {
  const r = rng(seed);
  const input = Array.from({ length: count }, () => randomEntry(r));
  return readProviderEntries(input).entries;
}

test("accepted provider keywords are unique without regard to case", () => {
  let checked = 0;
  for (let seed = 1; seed <= 300; seed++) {
    const entries = accepted(seed, 40);
    const keys = entries.map((e) => e.keyword?.toLowerCase()).filter((k): k is string => !!k);
    assert.equal(new Set(keys).size, keys.length, `seed ${seed}`);
    checked += keys.length;
  }
  assert.ok(checked > 500, `only ${checked} keywords were compared`);
});

test("an accepted provider is either global or keyword-bound, and a suggest endpoint without a keyword is global", () => {
  let checked = 0;
  for (let seed = 1; seed <= 300; seed++) {
    for (const e of accepted(seed, 40)) {
      assert.ok(!(e.global === true && e.keyword !== undefined), `seed ${seed}`);
      if (e.suggest !== undefined && e.keyword === undefined) assert.equal(e.global, true, `seed ${seed}`);
      assert.ok(e.rows !== undefined || e.url !== undefined || e.suggest !== undefined, `seed ${seed}: an entry has nothing to show`);
      checked++;
    }
  }
  assert.ok(checked > 300);
});

test("providerConfigs gives every provider a distinct id, and global exactly when it has no keyword", () => {
  let checked = 0;
  for (let seed = 1; seed <= 300; seed++) {
    const configs = providerConfigs(accepted(seed, 40));
    assert.equal(new Set(configs.map((c) => c.id)).size, configs.length, `seed ${seed}`);
    for (const c of configs) assert.equal(c.global, c.keyword === undefined, `seed ${seed}`);
    checked += configs.length;
  }
  assert.ok(checked > 300);
});

test("readProviderEntries keeps at most 32 providers and 200 rows each", () => {
  for (let seed = 1; seed <= 100; seed++) {
    const entries = accepted(seed, 60);
    assert.ok(entries.length <= PROVIDER_CONFIG_LIMITS.providers, `seed ${seed}`);
    for (const e of entries) assert.ok((e.rows?.length ?? 0) <= PROVIDER_CONFIG_LIMITS.rows, `seed ${seed}`);
  }
  const big = readProviderEntries(Array.from({ length: 40 }, (_, i) => ({ keyword: `k${i}`, rows: [{ title: "t", url: "https://e.example/" }] })));
  assert.equal(big.entries.length, PROVIDER_CONFIG_LIMITS.providers);
});

const LOOPBACK = /^http:\/\/(?:127\.0\.0\.1|localhost|\[::1\])(?::\d{1,5})?[/?]/i;

test("isRemoteEndpoint accepts only https, or loopback http, and only with a query slot", () => {
  const schemes = ["https://", "HTTPS://", "http://", "http://localhost:8080/", "http://127.0.0.1/", "http://[::1]?", "ftp://", "javascript:", "https:", ""];
  const hosts = ["example.com", "localhost", "evil.com/@x", "x y", "[::1]", "127.0.0.1:99999", ""];
  const tails = ["/?q={query}", "?q={query}", "{query}", "/s", "?q={q}", "/{query}/{query}", ""];
  let accepted = 0;
  for (const s of schemes) for (const h of hosts) for (const t of tails) {
    const template = `${s}${h}${t}`;
    if (!isRemoteEndpoint(template)) continue;
    accepted++;
    assert.ok(template.includes("{query}"), template);
    assert.ok(/^https:\/\//i.test(template) || LOOPBACK.test(template.split("{query}").join("q")), template);
  }
  assert.ok(accepted > 10, `only ${accepted} endpoints were accepted`);
});

test("a provider title of 1 to 60 characters is accepted, counting an emoji as one character", { todo: "@Neved4 until 2027-03-31: title length counts UTF-16 units, so 31 emoji (31 characters) are rejected; repro: readProviderEntries([{ title: '😀'.repeat(31), rows: [{ title: 'a', url: 'https://a.example/' }] }]).entries.length === 0" }, () => {
  const entries = readProviderEntries([{ title: "😀".repeat(31), rows: [{ title: "a", url: "https://a.example/" }] }]).entries;
  assert.equal(entries.length, 1);
});
