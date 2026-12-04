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


test("a sidebar edit preserves the combined order of three compatible partial tile copies", () => {
  reset();
  const windows = Array.from({ length: 3 }, () => S().createWindow({}));
  const [main] = windows;
  const pin = (name) => S().pinTabs([S().newTab(main, { url: `https://${name}.example/` })], true);
  for (const name of ["a", "c", "b", "d"]) pin(name);
  const sidebar = S().newTab(main, { url: "https://sidebar.example/" });
  S().setFocusedWindow(main);
  windows.forEach((w, i) => {
    const absent = ["b", "c", "ad"][i];
    const missing = [...absent].map((name) => tileOf(w, "default", `https://${name}.example/`));
    S().windows[w].tabIds = S().windows[w].tabIds.filter((id) => !missing.includes(id));
    for (const id of missing) delete S().tabs[id];
  });
  S().groupTabs([sidebar], { pinned: true });
  for (const w of windows) assert.deepEqual(topApps(w, "default"), ["a", "c", "b", "d"].map((name) => `https://${name}.example/`));
});
