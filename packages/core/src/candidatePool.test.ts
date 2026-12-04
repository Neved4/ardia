import assert from "node:assert/strict";
import { test } from "node:test";
import { poolFor, savedBookmark, savedVisit } from "./candidatePool.ts";
import { withRootSlash } from "./pageText.ts";

const row = (url: string) => ({ url, title: "t", favicon: null, visits: 1, lastVisit: 1 });

test("saved lookups treat a bare http(s) host as its root page", () => {
  const history = [row("https://example.com"), row("HTTP://Other.org?q=1"), row("https://deep.dev/a")];
  assert.equal(savedVisit(history, "https://example.com/"), history[0]);
  assert.equal(savedVisit(history, "https://example.com"), history[0]);
  assert.equal(savedVisit(history, "HTTP://Other.org/?q=1"), history[1]);
  assert.equal(savedVisit(history, "HTTP://Other.org?q=1"), history[1]);
  assert.equal(savedVisit(history, "http://Other.org?q=1"), undefined);
  assert.equal(savedVisit(history, "https://deep.dev/a#x"), undefined);
});

test("saved lookups agree with withRootSlash on tricky addresses", () => {
  const urls = ["http://", "https://", "https://a", "https://a/", "https://a?x", "https://a#f", "ftp://a", "https:/x", "HtTpS://ab#c", "https://?"];
  for (const url of urls) {
    const stored = row(url);
    assert.equal(savedBookmark([stored] as never, url), stored);
    for (const probe of urls) {
      const expected = withRootSlash(probe) === withRootSlash(url) ? stored : undefined;
      assert.equal(savedVisit([stored], probe), expected, `${probe} vs ${url}`);
    }
  }
});

test("rows appended to a history array are seen by the next pool and lookup", () => {
  const history: ReturnType<typeof row>[] = [row("https://a.dev/")];
  const bookmarks: never[] = [];
  assert.equal(poolFor(history, bookmarks).byKey.has("https://b.dev"), false);
  assert.equal(savedVisit(history, "https://b.dev/"), undefined);
  const added = row("https://b.dev/");
  history.push(added);
  assert.equal(poolFor(history, bookmarks).byKey.has("https://b.dev"), true);
  assert.equal(savedVisit(history, "https://b.dev/"), added);
});

test("bookmarks appended to a bookmark array are seen by the next pool and lookup", () => {
  const history = [row("https://a.dev/")];
  const bookmarks: { url: string; title: string; folder: string }[] = [];
  assert.equal(poolFor(history, bookmarks).byKey.has("https://c.dev"), false);
  const added = { url: "https://c.dev/", title: "C", folder: "x" };
  bookmarks.push(added);
  assert.equal(poolFor(history, bookmarks).byKey.has("https://c.dev"), true);
  assert.equal(savedBookmark(bookmarks, "https://c.dev/"), added);
});
