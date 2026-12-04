import assert from "node:assert/strict";
import { test } from "node:test";

const { useBrowser } = await import("../browser/store.ts");
const { importBookmarks } = await import("./apply.ts");

const S = () => useBrowser.getState();
const SEEDS = 8;

function mulberry32(seed) {
  let a = seed >>> 0;
  return () => {
    a = (a + 0x6d2b79f5) >>> 0;
    let t = a;
    t = Math.imul(t ^ (t >>> 15), t | 1);
    t ^= t + Math.imul(t ^ (t >>> 7), t | 61);
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
}

async function importOne(title, url) {
  S().hydrate({});
  await importBookmarks("default", { type: "folder", children: [{ type: "folder", role: "toolbar", children: [{ type: "url", title, url, dateAdded: 1 }] }] }, "Chrome");
  return Object.values(S().bookmarks.nodes).find((node) => node.kind === "url" && node.url === url);
}

test("pinned: an imported bookmark with an empty name keeps its name empty", async () => {
  const node = await importOne("", "https://untitled.example/");
  assert.ok(node, "the bookmark is imported");
  assert.equal(node.title, "");
});

test("seeded: an empty name stays empty for any imported URL", async () => {
  for (let seed = 1; seed <= SEEDS; seed++) {
    const rand = mulberry32(seed);
    const url = `https://site${Math.floor(rand() * 1e6)}.example/${seed}`;
    const node = await importOne("", url);
    assert.ok(node, `seed ${seed}: imported`);
    assert.equal(node.title, "", `seed ${seed}`);
  }
});

test("control: a named bookmark keeps its name", async () => {
  const node = await importOne("Docs", "https://docs.example/");
  assert.ok(node, "the bookmark is imported");
  assert.equal(node.title, "Docs");
});
