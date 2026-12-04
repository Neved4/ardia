import assert from "node:assert/strict";
import { test } from "node:test";

const { useSettingsSearch } = await import("./searchState.ts");
const { openSettings, SETTINGS_PANES } = await import("./settingsWindows.ts");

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

const leftOver = (query) => {
  useSettingsSearch.setState({ query, selected: 3, previewing: true });
  return useSettingsSearch.getState();
};

test("pinned: opening Settings at a pane drops a search left from before", () => {
  leftOver("fonts");
  openSettings("tabs");
  const after = useSettingsSearch.getState();
  assert.equal(after.query, "");
  assert.equal(after.selected, 0);
  assert.equal(after.previewing, false);
});

test("seeded: opening Settings at any pane drops whatever query was typed", () => {
  for (let seed = 1; seed <= SEEDS; seed++) {
    const rand = mulberry32(seed);
    const query = `q${Math.floor(rand() * 1e6)}`;
    const pane = SETTINGS_PANES[Math.floor(rand() * SETTINGS_PANES.length)];
    leftOver(query);
    openSettings(pane);
    assert.equal(useSettingsSearch.getState().query, "", `seed ${seed}: pane ${pane}`);
  }
});

test("control: opening Settings without a place leaves the search alone", () => {
  leftOver("fonts");
  openSettings();
  assert.equal(useSettingsSearch.getState().query, "fonts");
});
