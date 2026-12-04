import assert from "node:assert/strict";
import { test } from "node:test";

const { useBrowser } = await import("../browser/store.ts");
const { historyAdapter } = await import("./historyAdapter.ts");
const { HISTORY } = await import("./records.ts");
const { historyOf } = await import("../history/history.ts");
const { engineProfile } = await import("../browser/model.ts");

const S = () => useBrowser.getState();
const SEEDS = 10;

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

function seedHistory(url, localTitle, now) {
  S().hydrate({});
  const engine = engineProfile(S(), "default");
  useBrowser.setState((s) => ({
    history: { ...s.history, [engine]: { list: [{ url, title: localTitle, favicon: null, visits: 1, lastVisit: now, visitTimes: [now] }], floor: 0, ready: true } },
  }));
}

async function syncIn(url, syncedTitle, now) {
  const visible = new Map([[`${HISTORY}${url}`, { t: syncedTitle, n: 2, vt: [now - 60_000, now] }]]);
  await historyAdapter("default").apply(visible, [`${HISTORY}${url}`]);
  return historyOf(S(), "default").find((e) => e.url === url);
}

test("pinned: a synced visit keeps the title this Mac's history list has", async () => {
  const now = Date.now();
  seedHistory("https://pinned.example/", "Local title", now);
  const entry = await syncIn("https://pinned.example/", "Remote title", now);
  assert.ok(entry, "the entry is still listed");
  assert.equal(entry.title, "Local title");
});

test("seeded: any non-empty local title survives a synced visit with a different title", async () => {
  for (let seed = 1; seed <= SEEDS; seed++) {
    const rand = mulberry32(seed);
    const now = Date.now();
    const url = `https://site${seed}-${Math.floor(rand() * 1e6)}.example/`;
    const local = `Local ${Math.floor(rand() * 1e6)}`;
    const remote = `Remote ${Math.floor(rand() * 1e6)}`;
    seedHistory(url, local, now);
    const entry = await syncIn(url, remote, now);
    assert.ok(entry, `seed ${seed}: listed`);
    assert.equal(entry.title, local, `seed ${seed}`);
  }
});

test("control: an empty local title takes the synced title", async () => {
  const now = Date.now();
  seedHistory("https://control.example/", "", now);
  const entry = await syncIn("https://control.example/", "Remote title", now);
  assert.ok(entry, "the entry is listed");
  assert.equal(entry.title, "Remote title");
});
