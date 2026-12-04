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


const syncRemoves = (id) => {
  const s = S();
  const windowId = s.tabs[id].windowId;
  const tabs = Object.fromEntries(Object.entries(s.tabs).filter(([k]) => k !== id));
  const window = { ...s.windows[windowId], tabIds: s.windows[windowId].tabIds.filter((k) => k !== id) };
  writes.fromSync(() => useBrowser.setState({ tabs, windows: { ...s.windows, [windowId]: window } }));
};

for (const stale of ["title", "row"]) test(`repairing a stale ${stale} does not rewrite another profile's Top App`, () => {
  reset();
  const { w: main, work } = spaces();
  const other = S().createWindow({});
  const groupTab = S().newTab(main, { url: "https://sidebar.example/" });
  const workTile = tileOf(main, work, "https://mail.com");
  writes.fromSync(() => S().updateTab(workTile, { customTitle: "Work renamed through Sync" }));
  const from = tileOf(main, "default", "https://mail.com");
  const donor = tileOf(other, "default", "https://mail.com");
  if (stale === "row") S().tabs[from] = { ...S().tabs[from], pin: { as: "row" } };
  else S().tabs[donor] = { ...S().tabs[donor], customTitle: "Old replica name" };
  S().groupTabs([groupTab], { pinned: true });
  assert.deepEqual(topApps(main, "default"), ["https://mail.com"]);
  assert.deepEqual(topApps(other, "default"), ["https://mail.com"]);
  assert.deepEqual(topApps(main, work), ["https://mail.com"]);
  assert.equal(S().tabs[workTile].customTitle, "Work renamed through Sync");
});
