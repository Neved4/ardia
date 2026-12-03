import assert from "node:assert/strict";
import { test } from "node:test";
import { savedBookmark, savedVisit } from "./candidatePool.ts";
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
