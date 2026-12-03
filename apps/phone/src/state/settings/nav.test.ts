import assert from "node:assert/strict";
import { test } from "node:test";
import { closeSettings, closeSettingsFrom, followSettingsPath, offerAppIconPage, offerBrowseForMePage, offerSyncPages, openSettings, pushSettings, rememberSettingsScroll, settingsDestinationKeys, settingsNav, settingsPath, settingsRouteFromKey, settingsRouteKey, settingsScroll, type SettingsRoute } from "./nav.ts";

test("every settings route turns into a path key and back, a filter list keeping its id", () => {
  const routes: SettingsRoute[] = [{ page: "appearance" }, { page: "siteSettings" }, { page: "filterList", id: "easylist:v2" }, { page: "syncConnect" }, { page: "whatsSent" }];
  for (const route of routes) assert.deepEqual(settingsRouteFromKey(settingsRouteKey(route)), route);
  assert.equal(settingsRouteFromKey("nowhere"), null);
});

test("the native stack's path is the store's stack under the root, and a native pop leaves the store where the stack is", () => {
  openSettings();
  pushSettings({ page: "siteSettings" });
  pushSettings({ page: "filterLists" });
  assert.deepEqual(settingsPath(settingsNav().stack), ["siteSettings", "filterLists"]);
  followSettingsPath(["siteSettings"]);
  assert.deepEqual(settingsNav().stack, [{ page: "root" }, { page: "siteSettings" }]);
  assert.equal(settingsNav().popping, true);
  followSettingsPath([]);
  assert.deepEqual(settingsNav().stack, [{ page: "root" }]);
  closeSettings();
  followSettingsPath(["about"]);
  assert.equal(settingsNav().open, false);
});

test("where sync isn't offered, the sync pages are never opened or pushed, and the rest of Settings is untouched", () => {
  offerSyncPages(() => false);
  closeSettings();
  openSettings({ page: "sync" });
  assert.equal(settingsNav().open, false);
  openSettings({ page: "appearance" });
  assert.deepEqual(settingsNav().stack.map((route) => route.page), ["root", "appearance"]);
  for (const page of ["sync", "syncConnect", "syncWords", "syncScan"] as const) pushSettings({ page });
  assert.deepEqual(settingsNav().stack.map((route) => route.page), ["root", "appearance"]);
  offerSyncPages(() => true);
  pushSettings({ page: "sync" });
  assert.deepEqual(settingsNav().stack.map((route) => route.page), ["root", "appearance", "sync"]);
  closeSettings();
});

test("Browse for Me's page opens only where the phone offers it, as on iPhone, and never on Android", () => {
  closeSettings();
  assert.deepEqual(settingsRouteFromKey("browseForMe"), { page: "browseForMe" });
  offerBrowseForMePage(() => false);
  openSettings({ page: "browseForMe" });
  assert.equal(settingsNav().open, false);
  openSettings();
  pushSettings({ page: "browseForMe" });
  assert.deepEqual(settingsNav().stack.map((route) => route.page), ["root"]);
  offerBrowseForMePage(() => true);
  pushSettings({ page: "browseForMe" });
  assert.deepEqual(settingsNav().stack.map((route) => route.page), ["root", "browseForMe"]);
  closeSettings();
  offerBrowseForMePage(() => false);
});

test("the pages a Settings screen links to are mounted before the tap, so a pushed pane has its title from its first frame", () => {
  offerSyncPages(() => true);
  offerBrowseForMePage(() => false);
  assert.deepEqual(settingsDestinationKeys([{ page: "root" }]), ["sync", "general", "tabs", "appearance", "search", "siteSettings", "experimental"]);
  assert.deepEqual(settingsDestinationKeys([{ page: "root" }, { page: "general" }]), ["general", "defaultBrowser", "clearData", "whatsSent", "about"]);
  assert.deepEqual(settingsDestinationKeys([{ page: "root" }, { page: "siteSettings" }, { page: "filterLists" }, { page: "filterList", id: "easylist" }]), ["siteSettings", "filterLists", "filterList:easylist"]);
  assert.deepEqual(settingsDestinationKeys([{ page: "root" }, { page: "experimental" }]), ["experimental"]);
  offerSyncPages(() => false);
  assert.equal(settingsDestinationKeys([{ page: "root" }]).includes("sync"), false);
  offerSyncPages(() => true);
});

test("a late dismissal or path change from an earlier Settings sheet leaves a newer Settings as it is", () => {
  openSettings({ page: "siteSettings" });
  const earlier = settingsNav().generation;
  openSettings({ page: "appearance" });
  const newer = settingsNav().generation;
  assert.notEqual(earlier, newer);
  followSettingsPath(["filterLists"], earlier);
  assert.deepEqual(settingsNav().stack, [{ page: "root" }, { page: "appearance" }]);
  closeSettingsFrom(earlier);
  assert.equal(settingsNav().open, true);
  followSettingsPath([], newer);
  assert.deepEqual(settingsNav().stack, [{ page: "root" }]);
  closeSettingsFrom(newer);
  assert.equal(settingsNav().open, false);
});

test("the App Icon page opens from Appearance only where the phone offers icons to choose, and is mounted with Appearance's other links", () => {
  closeSettings();
  assert.deepEqual(settingsRouteFromKey(settingsRouteKey({ page: "appIcon" })), { page: "appIcon" });
  offerAppIconPage(() => false);
  openSettings({ page: "appearance" });
  pushSettings({ page: "appIcon" });
  assert.deepEqual(settingsNav().stack.map((route) => route.page), ["root", "appearance"]);
  assert.deepEqual(settingsDestinationKeys(settingsNav().stack), ["appearance", "theme"]);
  offerAppIconPage(() => true);
  assert.deepEqual(settingsDestinationKeys(settingsNav().stack), ["appearance", "theme", "appIcon"]);
  pushSettings({ page: "appIcon" });
  assert.deepEqual(settingsPath(settingsNav().stack), ["appearance", "appIcon"]);
  closeSettings();
  offerAppIconPage(() => false);
});

test("a scroll remembered under an earlier Settings sheet's generation never shows in a newer sheet, and closed Settings keep none", () => {
  openSettings({ page: "siteSettings" });
  const earlier = settingsNav().generation;
  assert.equal(typeof earlier, "number");
  rememberSettingsScroll("siteSettings", 240, earlier);
  assert.equal(settingsScroll("siteSettings"), 240);
  openSettings({ page: "siteSettings" });
  const newer = settingsNav().generation;
  assert.ok(newer > earlier);
  assert.equal(settingsScroll("siteSettings"), 0, "a new sheet starts at the top");
  rememberSettingsScroll("siteSettings", 900, earlier);
  assert.equal(settingsScroll("siteSettings"), 0, "a late write from the earlier sheet is dropped");
  rememberSettingsScroll("siteSettings", 310, newer);
  assert.equal(settingsScroll("siteSettings"), 310);
  closeSettings();
  rememberSettingsScroll("siteSettings", 700, newer);
  assert.equal(settingsScroll("siteSettings"), 0, "closed Settings keep nothing");
});

test("over any order of opens, closes and scroll writes, each page's scroll is only what the open sheet wrote under its own generation", () => {
  let seed = 7;
  const pick = (count: number) => {
    seed = (seed * 48271) % 2147483647;
    return seed % count;
  };
  const pages = ["root", "appearance", "siteSettings"] as const;
  const routes: SettingsRoute[] = [{ page: "root" }, { page: "appearance" }, { page: "siteSettings" }];
  for (let run = 0; run < 100; run++) {
    closeSettings();
    const generations: number[] = [];
    const written = new Map<string, number>();
    for (let step = 0; step < 40; step++) {
      const before = settingsNav().generation;
      const action = pick(4);
      if (action === 0) {
        openSettings(routes[pick(routes.length)]!);
      } else if (action === 1) {
        closeSettings();
      } else if (generations.length > 0) {
        const page = pages[pick(pages.length)]!;
        const y = 1000 * step + pick(1000);
        const generation = generations[pick(generations.length)]!;
        rememberSettingsScroll(page, y, generation);
        if (settingsNav().open && generation === settingsNav().generation) written.set(page, y);
      }
      const now = settingsNav();
      assert.equal(typeof now.generation, "number");
      if (now.generation !== before) {
        generations.push(now.generation);
        written.clear();
      }
      if (!now.open) written.clear();
      for (const page of pages) assert.equal(settingsScroll(page), written.get(page) ?? 0, `${page} at step ${step} of run ${run}`);
    }
  }
  closeSettings();
});
