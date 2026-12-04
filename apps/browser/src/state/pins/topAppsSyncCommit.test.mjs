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


test("one Sync commit can edit different tiles in separate windows", () => {
  reset();
  const a = S().createWindow({});
  const b = S().createWindow({});
  for (const name of ["a", "b"]) {
    S().pinTabs([S().newTab(a, { url: `https://${name}.example/` })], true);
  }
  const first = tileOf(a, "default", "https://a.example/");
  const second = tileOf(b, "default", "https://b.example/");
  const missing = tileOf(b, "default", "https://a.example/");
  S().setFocusedWindow(b);
  S().windows[b].tabIds = S().windows[b].tabIds.filter((id) => id !== missing);
  delete S().tabs[missing];
  writes.fromSync(() => useBrowser.setState((s) => ({ tabs: {
    ...s.tabs,
    [first]: { ...s.tabs[first], customTitle: "First" },
    [second]: { ...s.tabs[second], customTitle: "Second" },
  } })));
  for (const w of [a,b]) {
    assert.equal(S().tabs[tileOf(w, "default", "https://a.example/")].customTitle, "First");
    assert.equal(S().tabs[tileOf(w, "default", "https://b.example/")].customTitle, "Second");
  }
});
