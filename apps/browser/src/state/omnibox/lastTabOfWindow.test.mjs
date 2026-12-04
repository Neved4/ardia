import assert from "node:assert/strict";
import { test } from "node:test";

const { lastTabOfWindow } = await import("./newTabBarPolicy.ts");
const { hiddenEmptyCard } = await import("./newTabBarPolicy.ts");

const SEEDS = 200;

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

const KINDS = {
  asleep: { url: "https://asleep.example/", page: { kind: "asleep" } },
  hidden: { url: "", page: { kind: "empty" } },
  awake: { url: "https://awake.example/", page: { kind: "loaded" } },
};

// A window in profile "p" holding the closing tab plus the others, each built from a kind above.
function windowWith(others, { newTabOpens = "commandBar", pinnedClosing = false } = {}) {
  const tabs = {};
  const tabIds = [];
  const add = (id, spec, pin) => {
    tabs[id] = { id, windowId: "w", profileId: "p", pin: pin || undefined, url: spec.url, page: spec.page, lastActiveAt: 0 };
    tabIds.push(id);
  };
  add("closing", KINDS.awake, pinnedClosing);
  others.forEach((kind, i) => add(`t${i}`, KINDS[kind], false));
  return {
    tabs,
    windows: { w: { id: "w", profileId: "p", tabIds, kind: "regular" } },
    groups: {},
    splits: {},
    settings: { keepTopAppsRunning: false, newTabOpens, minimalismMode: false, newTabUrl: undefined },
  };
}

// Expected value from the parent's own exports only: the other tabs must each be asleep, or a
// hidden empty card while the command bar is the new-tab surface. Pinned closing tabs never count.
function expectedLast(others, newTabOpens, pinnedClosing) {
  if (pinnedClosing) return false;
  return others.every((kind) => kind === "asleep" || (kind === "hidden" && newTabOpens === "commandBar"));
}

test("pinned: closing the last visible tab while a hidden empty card remains leaves the window empty", () => {
  const s = windowWith(["hidden"]);
  assert.equal(hiddenEmptyCard(s, s.tabs.t0), true);
  assert.equal(lastTabOfWindow(s, "closing"), true);
});

test("seeded: lastTabOfWindow is true exactly when the other tabs are asleep or hidden empty cards", () => {
  for (let seed = 1; seed <= SEEDS; seed++) {
    const rnd = mulberry32(seed);
    const count = Math.floor(rnd() * 4);
    const others = Array.from({ length: count }, () => ["asleep", "hidden", "awake"][Math.floor(rnd() * 3)]);
    const newTabOpens = rnd() < 0.7 ? "commandBar" : "page";
    const s = windowWith(others, { newTabOpens });
    assert.equal(lastTabOfWindow(s, "closing"), expectedLast(others, newTabOpens, false), `seed ${seed} others ${others} newTabOpens ${newTabOpens}`);
  }
});

test("seeded: a pinned closing tab is never the last tab of its window", () => {
  for (let seed = 1; seed <= SEEDS; seed++) {
    const rnd = mulberry32(seed);
    const others = Array.from({ length: 1 + Math.floor(rnd() * 3) }, () => ["asleep", "hidden"][Math.floor(rnd() * 2)]);
    const s = windowWith(others, { pinnedClosing: true });
    assert.equal(lastTabOfWindow(s, "closing"), false, `seed ${seed} others ${others}`);
  }
});
