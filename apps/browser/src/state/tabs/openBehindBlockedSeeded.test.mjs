import assert from "node:assert/strict";
import { test } from "node:test";

const { useBrowser } = await import("../browser/store.ts");
const { openFromPage } = await import("./openFromPage.ts");
const { activeTabId } = await import("../browser/model.ts");

const S = () => useBrowser.getState();
const PERSONAL = { id: "default", name: "Personal", color: "plum", icon: null, createdAt: 0 };
const BLOCKED = "chrome-extension://fajbdaomknpkicfjcpipdmcpoamdmilh/document-blocked.html";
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

function windowWithPage() {
  S().hydrate({ profiles: { default: PERSONAL }, profileOrder: ["default"] });
  const w = S().createWindow({ url: "https://a.example/" });
  const a = S().windows[w].tabIds[0];
  S().activate(a);
  return { w, a };
}

function openBlocked(disposition, w, a, n) {
  const before = new Set(S().windows[w].tabIds);
  openFromPage({ url: `${BLOCKED}?n=${n}`, disposition, profile: "default" }, { windowId: w, profileId: "default", tabId: a });
  const added = S().windows[w].tabIds.filter((id) => !before.has(id));
  return { added, active: activeTabId(S(), w) };
}

test("pinned: a foreground open onto a blocked page does not take the front from the page that opened it", () => {
  const { w, a } = windowWithPage();
  const { added, active } = openBlocked("foreground", w, a, 0);
  assert.equal(added.length, 1, "the tab opens");
  assert.equal(active, a, "the opening page stays in front");
});

test("seeded: for any blocked-page URL, a foreground open leaves the opening page in front", () => {
  for (let seed = 1; seed <= SEEDS; seed++) {
    const rand = mulberry32(seed);
    const { w, a } = windowWithPage();
    const n = Math.floor(rand() * 1e6);
    const { active } = openBlocked("foreground", w, a, n);
    assert.equal(active, a, `seed ${seed}`);
  }
});

test("control: a foreground open onto an ordinary page still comes to the front", () => {
  const { w, a } = windowWithPage();
  openFromPage({ url: "chrome-extension://other/index.html", disposition: "foreground", profile: "default" }, { windowId: w, profileId: "default", tabId: a });
  assert.notEqual(activeTabId(S(), w), a);
});
