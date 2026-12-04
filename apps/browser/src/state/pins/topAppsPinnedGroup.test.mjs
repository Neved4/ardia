import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
const { useBrowser } = await import("../browser/store.ts");
const model = await import("../browser/model.ts");
const { flushPersistence, loadSession, startPersistence } = await import("../session/persist.ts");
const stub = await import("../../test-native/index.ts");
const folders = await import("./tileFolders.ts");
const writes = await import("./syncWrites.ts");
const topAppsMod = await import("./topApps.ts");
const { newShownMemo, shownPaneKeys } = await import("../windows/card.ts");

const S = () => useBrowser.getState();
const paneKeyOf = (id) => shownPaneKeys({ current: newShownMemo() }, S(), [id], {}).find((key) => key.startsWith(`${id}|`));
let optedOut = false;
const reset = (shared = true) => {
  S().hydrate({});
  optedOut = !shared;
  if (shared) S().updateProfile("default", { shareTopApps: true });
};
const shareTopApps = (on, ids = S().profileOrder.filter((id) => on || id !== "default")) => {
  optedOut = !on;
  for (const id of ids) S().updateProfile(id, { shareTopApps: on ? true : undefined });
};
const loaded = (id) => !!S().tabs[id]?.page.nav || !!S().tabs[id]?.page.adopt;
const shown = (w) => model.activeTabId(S(), w);
const view = (w, p) => model.viewTabIds(S(), w, p);
const topApps = (w, p) => view(w, p).filter((id) => S().tabs[id].pin?.as === "tile").map((id) => S().tabs[id].pinnedUrl);
const rows = (w, p) => view(w, p).filter((id) => S().tabs[id].pin?.as === "row").map((id) => S().tabs[id].pinnedUrl);
const tileOf = (w, p, url) => view(w, p).find((id) => !!S().tabs[id].pin && S().tabs[id].pinnedUrl === url);
const pages = (url) => Object.values(S().tabs).filter((t) => t.pinnedUrl === url && (t.page.nav || t.page.adopt));

function spaces({ shareWith = true } = {}) {
  const w = S().createWindow({ url: "https://mail.com" });
  const [mail] = S().windows[w].tabIds;
  S().newTab(w, { url: "https://a.com" });
  S().pinTabs([mail], true);
  S().activate(mail);
  if (!optedOut) S().updateProfile("default", { shareTopApps: true });
  const work = S().createProfile({ shareTopApps: !optedOut, name: "Work", shareWith: shareWith ? "default" : null });
  S().switchProfile(w, work);
  return { w, mail, work };
}


for (const missing of [9, 1, 2]) test(`pinned group edits preserve shared Top Apps when a window is missing ${missing}`, () => {
  reset();
  const shared = ["Work", "Home", "School", "Lazy"].map((name) => S().createProfile({ name, shareWith: "default", shareTopApps: true }));
  const independent = S().createProfile({ name: "Independent", shareWith: "default" });
  const main = S().createWindow({});
  const other = S().createWindow({});
  for (const p of [...shared.slice(0, 3), independent]) S().switchProfile(main, p);
  const pin = (url) => {
    const tab = S().newTab(main, { url });
    S().pinTabs([tab], true);
    return tab;
  };
  for (let n = 0; n < 4; n++) pin(`https://independent-${n}.example/`);
  const independentTiles = topApps(main, independent);
  S().switchProfile(main, "default");
  const sourceTiles = Array.from({ length: 9 }, (_, n) => pin(`https://shared-${n === 4 && missing === 1 ? 0 : n}.example/`));
  useBrowser.setState(folders.newTileFolder(S(), sourceTiles.slice(0, 4), "Apps").state);
  const tabs = Array.from({ length: 6 }, (_, n) => S().newTab(main, { url: `https://sidebar-${n}.example/` }));
  const layout = (w, p) => view(w, p).map((id) => S().tabs[id]).filter((t) => t.pin?.as === "tile").map((t) => [model.pinKeyOf(t), t.pin]);
  const expected = layout(other, "default");
  assert.equal(expected.length, 9);
  assert.equal(expected.filter(([, pin]) => pin.folder).length, 4);
  assert.equal(S().parkedPins[shared[3]].tabs.length, 9);
  for (const p of shared.slice(0, 3)) assert.deepEqual(layout(main, p), expected);

  if (missing === 2) {
    const keys = new Set(expected.slice(6).map(([key]) => key));
    const absent = view(other, "default").filter((id) => keys.has(model.pinKeyOf(S().tabs[id])));
    assert.equal(absent.length, 3);
    S().windows[other].tabIds = S().windows[other].tabIds.filter((id) => !absent.includes(id));
    for (const id of absent) delete S().tabs[id];
  }
  const absent = sourceTiles.slice(0, missing);
  S().windows[main].tabIds = S().windows[main].tabIds.filter((id) => !absent.includes(id));
  for (const id of absent) delete S().tabs[id];

  const group = S().groupTabs(tabs, { pinned: true });
  assert.equal(S().groups[group].pinKey ?? null, null);
  const checkTiles = () => {
    assert.deepEqual(layout(other, "default"), expected);
    assert.deepEqual(layout(main, "default"), expected);
    for (const p of shared.slice(0, 3)) assert.deepEqual(layout(main, p), expected);
    assert.deepEqual(topApps(main, independent), independentTiles);
  };
  checkTiles();
  assert.equal(S().parkedPins[shared[3]].tabs.length, 9);
  S().updateGroup(group, { name: "Renamed" });
  checkTiles();
  assert.ok(Object.values(S().groups).some((g) => g.windowId === other && g.name === "Renamed"));
  S().switchProfile(main, shared[3]);
  assert.deepEqual(layout(main, shared[3]), expected);
  S().switchProfile(main, "default");
  const withKey = (w, key) => view(w, "default").find((id) => model.pinKeyOf(S().tabs[id]) === key);
  S().setFocusedWindow(other);
  const missingInOther = [0, 8].map((i) => withKey(other, expected[i][0]));
  S().windows[other].tabIds = S().windows[other].tabIds.filter((id) => !missingInOther.includes(id));
  for (const id of missingInOther) delete S().tabs[id];
  S().togglePin(withKey(main, expected[8][0]));
  assert.deepEqual(layout(main, "default"), expected.slice(0, 8));
  assert.deepEqual(layout(other, "default"), expected.slice(0, 8));
  for (const p of shared) assert.deepEqual(layout(main, p), expected.slice(0, 8));
  S().pinTabs(view(main, "default").filter((id) => S().tabs[id].pin?.as === "tile"), false);
  for (const p of ["default", ...shared]) assert.deepEqual(layout(main, p), []);
  assert.deepEqual(layout(other, "default"), []);
  assert.deepEqual(topApps(main, independent), independentTiles);
});
