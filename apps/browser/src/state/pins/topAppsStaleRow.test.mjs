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


for (const edit of ["group", "reorder"]) {
  test(`an unrelated ${edit} across a stale row preserves its Top App`, () => {
    reset();
    const main = S().createWindow({});
    const other = S().createWindow({});
    const a = S().newTab(main, { url: "https://a.example/" });
    const mail = S().newTab(main, { url: "https://mail.example/" });
    const b = S().newTab(main, { url: "https://b.example/" });
    S().placeTabs([a, mail, b], { pinned: true, row: true });
    S().setFocusedWindow(main);
    const tile = tileOf(other, "default", "https://mail.example/");
    S().tabs[tile] = { ...S().tabs[tile], pin: model.TILE_PIN };
    if (edit === "group") S().groupTabs([a, b], { name: "Both", pinned: true });
    else S().placeTabs([b], { pinned: true, row: true, beforeId: a });
    for (const w of [main, other]) {
      assert.deepEqual(topApps(w, "default"), ["https://mail.example/"]);
      if (edit === "group") {
        const group = Object.values(S().groups).find((g) => g.windowId === w && g.name === "Both");
        assert.deepEqual(group?.tabIds.map((id) => S().tabs[id].url), ["https://a.example/", "https://b.example/"]);
      } else {
        assert.deepEqual(rows(w, "default"), ["https://b.example/", "https://a.example/"]);
      }
    }
  });
}

