import assert from "node:assert/strict";
import { test } from "node:test";

const { useBrowser } = await import("../browser/store.ts");
const { openFind } = await import("../find/actions.ts");
const { runPeekCommand } = await import("./actions.ts");
const { activeTabId } = await import("../browser/model.ts");
const { shownPeek } = await import("./peek.ts");
const { webviews } = await import("../../platform/webviews.ts");

const S = () => useBrowser.getState();
const PERSONAL = { id: "default", name: "Personal", color: "plum", icon: null, createdAt: 0 };
const settle = () => new Promise((resolve) => setTimeout(resolve, 0));
const SEEDS = 12;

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

function windowWithPeek(extraTabs) {
  S().hydrate({ profiles: { default: PERSONAL }, profileOrder: ["default"] });
  const w = S().createWindow({ url: "https://a.example/" });
  const a = S().windows[w].tabIds[0];
  for (let i = 0; i < extraTabs; i++) S().newTab(w, { url: `https://x${i}.example/`, background: true });
  S().activate(a);
  const peek = S().openPeek(a, "https://peek.example/page", { x: 100, y: 200 });
  assert.ok(peek && shownPeek(S(), w), "a Peek shows");
  return { w, a, peek };
}

test("pinned: closeTab with Find open in a Peek dismisses the Peek and its Find bar", async () => {
  const { w, a, peek } = windowWithPeek(1);
  webviews.set(peek, { focus: async () => {}, stopFinding: async () => {} });
  openFind(peek);
  assert.equal(runPeekCommand("closeTab", w), true);
  await settle();
  assert.equal(shownPeek(S(), w), undefined, "the Peek is gone");
  assert.notEqual(S().find[peek]?.open, true, "its Find bar went with it");
  assert.equal(activeTabId(S(), w), a);
});

test("seeded: closeTab with Find open dismisses the Peek whatever the window's other tabs", async () => {
  for (let seed = 1; seed <= SEEDS; seed++) {
    const rand = mulberry32(seed);
    const extra = Math.floor(rand() * 4);
    const { w, a, peek } = windowWithPeek(extra);
    webviews.set(peek, { focus: async () => {}, stopFinding: async () => {} });
    openFind(peek);
    runPeekCommand("closeTab", w);
    await settle();
    assert.equal(shownPeek(S(), w), undefined, `seed ${seed}: Peek still shown`);
    assert.ok(S().tabs[a], `seed ${seed}: page under the Peek stays`);
  }
});

test("control: closeTab in a Peek without Find dismisses the Peek", async () => {
  const { w, a } = windowWithPeek(0);
  assert.equal(runPeekCommand("closeTab", w), true);
  await settle();
  assert.equal(shownPeek(S(), w), undefined);
  assert.ok(S().tabs[a]);
});
