import assert from "node:assert/strict";
import { test } from "node:test";
import { buildSuggestions } from "./suggest.ts";

// Invariant restored by 794f2f06e: inline completion of a typed host stops at the
// site's host. It never adds a path, a query, or a fragment, so the text the bar
// fills in is always a host the user can accept with Enter and understand. A long
// query URL in history must not complete the bar past its host.

const now = Date.UTC(2026, 8, 24);

function seeded(seed: number) {
  let s = seed >>> 0;
  const next = () => ((s = (Math.imul(s, 1664525) + 1013904223) >>> 0) / 2 ** 32);
  return {
    pick: <T,>(items: readonly T[]) => items[Math.floor(next() * items.length)]!,
    int: (n: number) => Math.floor(next() * n),
  };
}

const HOSTS = ["x.com", "github.com", "mail.google.com", "accounts.google.com", "news.example.org", "shop-1.example.io"];
const PATHS = ["", "/", "/home", "/m/inbox", "/v3/signin/identifier", "/p/9"];
const QUERIES = ["", "?q=1", "?continue=https%3A%2F%2Fmail.google.com%2F&service=mail", "?utm_source=x"];
const FRAGMENTS = ["", "#inbox"];

function randomHistory(r: ReturnType<typeof seeded>) {
  const count = 3 + r.int(5);
  return Array.from({ length: count }, () => ({
    url: `https://${r.pick(HOSTS)}${r.pick(PATHS)}${r.pick(QUERIES)}${r.pick(FRAGMENTS)}`,
    title: "Page",
    favicon: null,
    visits: 1 + r.int(50),
    lastVisit: now - r.int(10_000),
  }));
}

for (let seed = 1; seed <= 20; seed++) {
  test(`seed ${seed}: inline completion of a host never adds a path, query, or fragment`, () => {
    const r = seeded(seed);
    const history = randomHistory(r);
    const host = r.pick(HOSTS);
    for (let k = 1; k <= host.length; k++) {
      const typed = host.slice(0, k);
      const { completion } = buildSuggestions(typed, { tabs: [], history }, { now });
      assert.ok(!/[/?#=&]/.test(completion), `typed ${JSON.stringify(typed)} completes to ${JSON.stringify(completion)}`);
    }
  });
}

test("pinned example: 'x' completes to the host, not to the page's path", () => {
  const history = [{ url: "https://x.com/home", title: "Home", favicon: null, visits: 40, lastVisit: now - 1000 }];
  assert.equal(buildSuggestions("x", { tabs: [], history }, { now }).completion, ".com");
});
