import assert from "node:assert/strict";
import { test } from "node:test";
import { markdownLink } from "./cleanUrl.ts";

// Invariant restored by 51d905ec5: a copied or shared Markdown link never carries a
// tracking parameter, in its label or its destination, and its destination ends where
// the link does. The title and the URL can both carry the tracked address, and a
// parenthesis or a line break in the URL must not close the link early.

function seeded(seed: number) {
  let s = seed >>> 0;
  const next = () => ((s = (Math.imul(s, 1664525) + 1013904223) >>> 0) / 2 ** 32);
  return {
    pick: <T,>(items: readonly T[]) => items[Math.floor(next() * items.length)]!,
    int: (n: number) => Math.floor(next() * n),
  };
}

const TRACKERS = ["utm_source=news", "utm_medium=email", "fbclid=IwAR0abc", "gclid=Cj0KCQ", "mc_eid=123"];
const SAFE = ["page=2", "q=a%20b", "id=42", "color=red"];
const ODD = ["a)b", "x(y", "sp ace", "tab\there", "line\nbreak", "<tag>", "amp&lt;"];

function randomUrl(r: ReturnType<typeof seeded>) {
  const path = r.pick(["", "/post", "/a)b", "/x y", "/p(1)"]).replace(/ /g, "%20");
  const params = [r.pick(TRACKERS), r.pick(SAFE), r.pick(TRACKERS)].filter((_, i) => i !== 1 || r.int(2) === 0);
  const extra = r.int(3) === 0 ? r.pick(ODD) : "";
  const query = [...params, extra].filter(Boolean).join("&");
  return `https://news.example${path}${query ? `?${query}` : ""}`;
}

const TRACKER_NAME = /(^|[?&])(utm_|fbclid=|gclid=|mc_eid=)/i;

// Reads the destination the way a CommonMark reader does: <...> form, or a balanced
// run with no unescaped space, returning where the destination ends.
function destinationEnd(text: string, start: number): number | null {
  if (text[start] === "<") {
    for (let i = start + 1; i < text.length; i++) {
      if (text[i] === "\\") i++;
      else if (text[i] === ">") return i + 1;
      else if (text[i] === "\n") return null;
    }
    return null;
  }
  let depth = 0;
  for (let i = start; i < text.length; i++) {
    const c = text[i];
    if (c === "\\") i++;
    else if (c === "(") depth++;
    else if (c === ")") {
      if (depth === 0) return i;
      depth--;
    } else if (/\s/.test(c!)) return null;
  }
  return null;
}

function assertOneLink(markdown: string, url: string, label: string) {
  const open = markdown.indexOf("](");
  assert.ok(open > 0 && markdown.startsWith("["), `${label}: not a link: ${JSON.stringify(markdown)}`);
  const end = destinationEnd(markdown, open + 2);
  assert.ok(!/[\r\n]/.test(markdown.slice(open + 2)), `${label}: a line break in the destination: ${JSON.stringify(markdown)}`);
  assert.equal(end !== null && markdown[end] === ")" && end === markdown.length - 1, true, `${label}: the destination closes early in ${JSON.stringify(markdown)} for ${JSON.stringify(url)}`);
}

for (let seed = 1; seed <= 25; seed++) {
  test(`seed ${seed}: copied links carry no tracking parameter and stay one link`, () => {
    const r = seeded(seed);
    for (let i = 0; i < 40; i++) {
      const url = randomUrl(r);
      const asUrl = markdownLink(url, url);
      const asFallback = markdownLink("", url);
      for (const [label, md] of [["title=url", asUrl], ["empty title", asFallback]] as const) {
        assert.ok(!TRACKER_NAME.test(md), `${label}: tracker left in ${JSON.stringify(md)}`);
        assertOneLink(md, url, label);
      }
    }
  });
}

test("pinned example: a title that is the tracked URL is stripped, and a ')' in the URL does not end the link", () => {
  const tracked = "https://news.example/post?utm_source=news&id=7";
  assert.equal(markdownLink(tracked, tracked), "[https://news.example/post?id=7](https://news.example/post?id=7)");
  assertOneLink(markdownLink("t", "https://news.example/a)b?utm_medium=x"), "https://news.example/a)b", "pinned");
});
