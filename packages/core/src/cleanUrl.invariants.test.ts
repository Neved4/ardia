// Invariants for cleanUrl: property tests (fixed-seed generator), not proofs.
import assert from "node:assert/strict";
import { test } from "node:test";
import { cleanUrl, cleanUrlReport } from "./cleanUrl.ts";

function rng(seed: number) {
  let s = seed >>> 0;
  const next = () => ((s = (Math.imul(s, 1664525) + 1013904223) >>> 0) / 4294967296);
  const int = (n: number) => Math.floor(next() * n);
  return { int, pick: <T,>(l: readonly T[]): T => l[int(l.length)]! };
}

const KEYS = ["utm_source", "gclid", "fbclid", "si", "q", "page", "id", "UTM_Medium", "ref", "tag", "x"];
const VALUES = ["", "1", "abc", "a%20b", "x+y"];

test("cleanUrl keeps scheme, host and path, and keeps the fragment", () => {
  for (let seed = 1; seed <= 300; seed++) {
    const r = rng(seed);
    const pairs = Array.from({ length: r.int(6) }, () => `${r.pick(KEYS)}=${r.pick(VALUES)}`);
    const hash = r.int(2) ? `#${r.pick(["top", "", "a-b"])}` : "";
    const url = `https://example.com/p/${r.pick(["a", "b"])}${pairs.length ? `?${pairs.join("&")}` : ""}${hash}`;
    const out = cleanUrl(url);
    assert.ok(out.startsWith("https://example.com/p/"), `${url} -> ${out}`);
    if (hash) assert.ok(out.endsWith(hash), `${url} -> ${out}`);
  }
});

test("cleanUrl never keeps a known global tracking parameter", () => {
  for (let seed = 1; seed <= 300; seed++) {
    const r = rng(seed);
    const pairs = Array.from({ length: 1 + r.int(5) }, () => `${r.pick(KEYS)}=${r.pick(VALUES)}`);
    const out = cleanUrl(`https://example.com/?${pairs.join("&")}`);
    const kept = (out.split("?")[1] ?? "").split("&").map((p) => p.split("=")[0]!.toLowerCase());
    for (const key of kept) {
      assert.ok(!key.startsWith("utm_") && !["gclid", "fbclid"].includes(key), `kept ${key} in ${out}`);
    }
  }
});

test("cleanUrl leaves a url with no tracking parameters unchanged", () => {
  const url = "https://example.com/a?q=1&page=2#top";
  assert.equal(cleanUrl(url), url);
  assert.equal(cleanUrlReport(url).removedTracker, false);
});

test("cleanUrl reports a removed tracker exactly when it removes one", () => {
  const withTracker = cleanUrlReport("https://example.com/?utm_source=x&q=1");
  assert.equal(withTracker.removedTracker, true);
  assert.equal(withTracker.url, "https://example.com/?q=1");
});

test("cleanUrl leaves non-http urls unchanged", () => {
  for (const url of ["javascript:alert(1)?utm_source=x", "file:///tmp/a?gclid=1", "ftp://e.com/?utm_source=x"]) {
    assert.equal(cleanUrl(url), url);
  }
});
