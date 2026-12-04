import { createDocument, documentSaved, writeDocument } from "../../platform/documents";
import { SESSION_DOCUMENT } from "./sessionDocument";
import { cosmeticChange, doc, field, listed, type Doc } from "./documentJson";
import { useBrowser, type BrowserState } from "../browser/store";
import { isIncognitoProfile, tabsShownIn } from "../browser/model";
import { earlyLaunchTabOn, launchTab, linkProfile } from "../tabs/launchTab";
import { launchBackdrop } from "../windows/launchBackdrop";
import { restoreLaunchLook, saveLaunchLook } from "../windows/launchLook";
import { isPeekTab } from "../peek/peek";
import type { Tab } from "../browser/types";
import { downloadSession } from "../downloads/downloadsSlice";
import { anyDownloadProgress, withLiveProgress } from "../downloads/progress";
import { noteDownloadHistoryWrite } from "../telemetry/downloadWork";
import { noteSessionBackup, noteSessionFromOtherShell, noteSessionSetAside, noteSessionSetAsideFailure, noteSessionWrite, timeSessionSave } from "../telemetry/sessionWrites";
import { saveBeforeQuit } from "../app/quit";
import { landHeldPins, pinGuard, savedAfterPins } from "./pinGuard";
import { fromNewerBuild, keepAsideGate, rollingBackups, writeGate, type WriteGate } from "./sessionSafety";
import { consentToken } from "../telemetry/consentPeriod";
import { isRegularWindow } from "../windows/small";
import { savedPage } from "./savedShapes";
import { SESSION_VERSION } from "./savedSession";
import { parseSettingsMeta } from "../settings/settings";
import { retiredDefaultsAppliedSince } from "../settings/retiredDefaults";
import { DOWNLOADS_DOCUMENT, DOWNLOADS_VERSION, hydrateAtLaunch, OLDER_BUILD_SESSION_DOCUMENT, wholeBackup, type LaunchOverrides } from "./launchSession";

export { parseSession, SESSION_MIGRATIONS, SESSION_VERSION } from "./savedSession";

export { loadSession } from "./launchSession";

const SAVE_DELAY_MS = 800;
const COSMETIC_SAVE_DELAY_MS = 10_000;
const publicTab = (t: { profileId: string }) => !isIncognitoProfile(t.profileId);
const publicProfiles = <T,>(byProfile: Record<string, T>) => Object.fromEntries(Object.entries(byProfile).filter(([profileId]) => publicTab({ profileId })));

const persistedTab = (t: Tab) => ({ ...t, page: savedPage(t) });
const savedWindows = (s: Pick<BrowserState, "windows">) =>
  Object.values(s.windows).filter(isRegularWindow).map(({ chromeWindow: _c, kind: _k, ...w }) => ({ ...w, incognito: false }));
const savedWindowsWithTabsShown = (s: Pick<BrowserState, "windows" | "settings">) => savedWindows(s).map((w) => ({ ...w, sidebarOpen: tabsShownIn(s, w.id) }));
const savedWindowIds = (s: Pick<BrowserState, "windows">) => new Set(savedWindows(s).map((w) => w.id));
const savedFocus = (s: Pick<BrowserState, "windows" | "ui">) => {
  const kept = savedWindowIds(s);
  return s.ui.focusOrder.find((id) => kept.has(id)) ?? null;
};

const SESSION_FIELDS = {
  profiles: field(["profiles"], (s) => s.profiles),
  profileOrder: field(["profileOrder"], (s) => s.profileOrder),
  orphanedProfileData: field(["orphanedProfileData"], (s) => s.orphanedProfileData),
  settings: field(["settings"], (s) => s.settings),
  settingsMeta: field(["settingsMeta"], (s) => s.settingsMeta),
  windows: field(["windows", "settings"], savedWindowsWithTabsShown),
  windowOrder: field(["windows", "windowOrder"], (s) => {
    const kept = savedWindowIds(s);
    return s.windowOrder.filter((id) => kept.has(id));
  }),
  focusedWindowId: field(["windows", "ui"], savedFocus),
  lastProfileId: field(["ui"], (s) => s.ui.lastProfileId),
  launchTab: field(["windows", "tabs", "settings", "profiles", "ui"], (s) => (earlyLaunchTabOn() ? launchTab(s, savedFocus(s)) : null)),
  launchBackdrop: field(["windows", "profiles", "ui", "settings"], (s) => (earlyLaunchTabOn() ? launchBackdrop(s, savedFocus(s)) : null)),
  linkProfile: field(["windows", "profiles", "ui", "windowOrder", "settings"], (s) => (earlyLaunchTabOn() ? linkProfile(s) : null)),
  tabs: field(["windows", "tabs", "peeks"], (s) => {
    const kept = savedWindowIds(s);
    return listed(Object.values(s.tabs).filter((t) => kept.has(t.windowId) && !isPeekTab(s, t.id)), persistedTab);
  }),
  groups: field(["windows", "groups"], (s) => {
    const kept = savedWindowIds(s);
    return listed(Object.values(s.groups).filter((g) => kept.has(g.windowId)));
  }),
  splits: field(["windows", "splits"], (s) => {
    const kept = savedWindowIds(s);
    return listed(Object.values(s.splits).filter((v) => kept.has(v.windowId)));
  }),
  closedTabs: field(["closedTabs"], (s) => listed(s.closedTabs.filter((c) => publicTab(c.tab)))),
  closedWindows: field(["closedWindows", "settings"], (s) =>
    s.closedWindows.filter((c) => c.tabs.every(publicTab)).map((c) => ({ ...c, window: { ...c.window, sidebarOpen: !(c.window.autoHideTabs ?? s.settings.autoHideTabs) } })),
  ),
  parkedPins: field(["parkedPins"], (s) => publicProfiles(s.parkedPins)),
  pinChoices: field(["pinChoices"], (s) => publicProfiles(s.pinChoices)),
  pinSync: field(["pinSync"], (s) => publicProfiles(s.pinSync)),
  topAppsMerged: field(["topAppsMerged"], (s) => s.topAppsMerged),
  syncMark: field(["syncMark"], (s) => s.syncMark),
  closedGroups: field(["closedGroups"], (s) => s.closedGroups.filter((c) => c.tabs.every(publicTab))),
  deletedGroups: field(["deletedGroups"], (s) => s.deletedGroups.filter((c) => c.tabs.every(publicTab))),
  cleanedTabs: field(["cleanedTabs"], (s) => s.cleanedTabs.filter((c) => publicTab(c.tab))),
};

const DOWNLOADS_FIELDS = {
  downloads: field(["downloads", "profiles"], (s) =>
    withLiveProgress(s.downloads.filter((d) => downloadSession(s, d) === null)).map((d) => (d.state === "downloading" ? { ...d, state: "failed" } : d)),
  ),
};

const DOCS: Doc[] = [doc(DOWNLOADS_DOCUMENT, DOWNLOADS_VERSION, DOWNLOADS_FIELDS), doc(SESSION_DOCUMENT, SESSION_VERSION, SESSION_FIELDS)];

let sessionFile = SESSION_DOCUMENT;

function write(name: string, json: string): boolean {
  try {
    writeDocument(name, json);
    return true;
  } catch (error) {
    console.warn(`Couldn't save ${name}`, error);
    return false;
  }
}

let flush: () => void = () => {};
let unstaged: () => boolean = () => false;
let pinsLanding: () => Promise<void> | null = () => null;
let resume: () => void = () => {};
let stageDownloads: () => void = () => {};
let frozen = false;
let sessionGated: () => boolean = () => false;

export const sessionWritesBlocked = () => sessionGated();

export function flushPersistence({ final = false } = {}): boolean {
  const saving = !frozen;
  if (final && anyDownloadProgress()) stageDownloads();
  flush();
  if (final && !frozen) saveLaunchLook(useBrowser.getState());
  if (final) frozen = true;
  return saving;
}

export async function sessionSaved(): Promise<boolean> {
  if (!(await savedAfterPins(flushPersistence, unstaged, pinsLanding))) return false;
  try {
    await documentSaved(sessionFile);
    return !frozen;
  } catch {
    return false;
  }
}

export function resumePersistence() {
  frozen = false;
  resume();
}

let restoredAtLaunch = false;
let realignedAtLaunch = 0;

export const sessionRestoredAtLaunch = () => restoredAtLaunch;
export const windowsRealignedToAutoHideTabsAtLaunch = () => realignedAtLaunch;

