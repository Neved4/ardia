# Issues taken (batch 7)

Target: ardia-browser/ardia (upstream main). Fork: Neved4/ardia. Slice: /tmp/ardia-triage/slice-7.txt (50 open issues).
Goal: 20 PRs, one issue each, with a regression test where feasible. Only high-value, low-effort code-level bugs.

Result: shortfall. 0 of 20 picks qualified. Every slice issue is skipped with the reason below.

Selection checks: open, no assignee, no open PR whose body closes the issue (checked with `gh pr list --state open`), and not listed in issues-taken1.md or issues-taken2.md (#6163 and #6403 are in batch 1 and were excluded).
CONTRIBUTING.md also requires the `bug` label for outside PRs. Most slice issues have no label, which blocks PRs even when the bug is real.

Status values: planned, taken, PR open, skipped (reason).

| Issue | Title | Status | Branch | PR | Test | Subagent |
| --- | --- | --- | --- | --- | --- | --- |
| #4245 | 1Password extension can't be unlocked with Touch ID in Ardia (prompts for password) | skipped (macOS native Touch ID path in the 1Password extension, not reproducible by reading) | | | | |
| #4246 | A problem with the Dia browser window. | skipped (macOS window layout, visual check needed) | | | | |
| #4273 | Frozen when brought into focus from Stage Manager | skipped (macOS Stage Manager freeze, needs a live Mac) | | | | |
| #4326 | Square window corners on Linux | skipped (Linux window corner geometry, visual check needed) | | | | |
| #4343 | Plugins v3: signed /r/ registry installer, semver dependency resolver, auto-updater, revocations, and per-profile scoping | skipped (Plugins v3 epic, feature work) | | | | |
| #4344 | Plugins v3: rich runtime APIs, isolated content scripts (Chromium + WebKit), watchdog, and cross-platform plugin-broker | skipped (Plugins v3 epic, feature work) | | | | |
| #4351 | Automatically signing out from youtube and web Instagram | skipped (Sign-out cause is in session/cookie handling, no code-level defect found by reading) | | | | |
| #4364 | Linux: Can't reproduce any song in open.spotify.com | skipped (Linux Widevine/playback, needs a live Linux run) | | | | |
| #4391 | Add a way to exclude bookmarks from command bar matches | skipped (Feature request to exclude bookmarks from matches) | | | | |
| #4406 | Linux: browser process SIGSEGV (likely use-after-free, 0xcdcd… pointer) in GLib main-loop dispatch, same stack twice on 0.2.47-nightly.6 | skipped (Native SIGSEGV in the browser process, needs a debug engine build) | | | | |
| #4427 | Font rendering on side bar | skipped (Font rendering, visual check needed) | | | | |
| #4434 | Feature suggestion: allow users to add custom search engines for Tab-to-search | skipped (Feature request for custom search engines) | | | | |
| #4446 | Performance hiccup | skipped (Sidebar animation performance, visual and perf check needed) | | | | |
| #4467 | Linux: a cross-site navigation shows one white frame between two dark pages | skipped (White frame between navigations is in the engine render path) | | | | |
| #4469 | Linux: Chromium's own download bubble pops up next to Ardia's downloads list | skipped (Download bubble is Chromium's own UI (engine C++)) | | | | |
| #4497 | Linux: UI freezes on Wayland (Hyprland) + preceding main-thread SIGSEGV UAF | skipped (Native use-after-free and UI freeze, needs a debug engine build) | | | | |
| #4499 | Linux: zygote crashes (SIGTRAP, "Sending zygote magic failed: Connection reset by peer") when a second launch hands a URL to the running Ardia | skipped (Zygote startup race in Chromium's launcher, engine-side) | | | | |
| #4539 | Page shifts when scrolling | skipped (Android only) | | | | |
| #4544 | Crash while an agent (OpenCode) opens about 14 research tabs | skipped (Crash has no stack trace, not reproducible by reading) | | | | |
| #4575 | Google Meet: "Scroll and zoom your presentation" doesn't work when presenting a tab | skipped (Google Meet presentation control, engine/page integration, needs a live Meet call) | | | | |
| #4581 | claude.ai session / auth token expires prematurely and repeatedly logs out | skipped (Session expiry cause is in cookie/session handling, not reproducible by reading) | | | | |
| #4603 | full screen media won't close | skipped (Fullscreen exit on Linux, engine and window path, needs a live Linux run) | | | | |
| #4627 | Twilio browser calls don't work (GoHighLevel CRM) | skipped (Twilio calling needs live microphone and call setup) | | | | |
| #4756 | CLI: a Playwright subcommand | skipped (Feature request for a Playwright subcommand) | | | | |
| #4771 | Linux: Import window overflows horizontally at 640px and clips the Continue button | skipped (GPUI Import window layout (crates/ardia-ui), visual check needed. the apps/desktop path in the issue no longer exists) | | | | |
| #4773 | Linux: Clear in Downloads can re-open an empty popover on Chromium removal echo | skipped (Downloads echo ordering depends on live Chromium events. apps/browser has no unit-test harness to add a regression test) | | | | |
| #4775 | Linux: hard scrolling and page loads freeze due to shell viewport/region observer and wheel hot paths | skipped (Cites apps/desktop, which no longer exists on main. perf work needing a Linux profile) | | | | |
| #4800 | Linux Flatpak: Netflix and Crunchyroll don't play | skipped (Flatpak Widevine sandbox, needs a live Linux Flatpak run) | | | | |
| #4830 | Picture in Picture: separate minimise (keep playing) and close (pause) buttons | skipped (Feature request for a separate minimise button) | | | | |
| #4851 | New Tab button hover fill animates away on unhover | skipped (macOS hover animation, visual check needed) | | | | |
| #4858 | Command bar bottom controls have uneven button bounds | skipped (macOS button geometry, visual check needed) | | | | |
| #4910 | Visible tabs require individual reloads after their Chromium renderers receive SIGTERM | skipped (Renderer kill recovery needs live reproduction and engine telemetry) | | | | |
| #4948 | Chromium settings: the tab hover card switches do nothing | skipped (Settings page is Chromium's own (engine), Ardia does not read the switches in its own code) | | | | |
| #5032 | [Linux] Ardia feels low-FPS on Hyprland from first-run setup | skipped (Linux performance report, needs a profile) | | | | |
| #5058 | Extension not showing | skipped (Windows only) | | | | |
| #5147 | CI: cache and restructure every workflow for speed (umbrella) | skipped (CI caching umbrella, measurement work, not a code bug) | | | | |
| #5679 | DRM failure after playback started: per-player decrypt-failure signal from the engine | skipped (DRM decrypt failure signal needs protected media and a design choice in page_script) | | | | |
| #5963 | Address bar color is wrong for Github | skipped (macOS GPUI address bar color, visual check needed) | | | | |
| #5974 | Prebuilt engine rows for linux-x64 a2af1c0b0976 | skipped (Generated engine table rows, published by engine CI) | | | | |
| #6150 | Command Bar closes when switching keyboard layout on GNOME | skipped (GPUI command bar on GNOME Wayland, needs a live session and input-method switch) | | | | |
| #6163 | Engine ac_bookmarks.cc: report GURL-rejected URLs in invalid[] and return canonical URLs from apply | skipped (Owned by batch 1 ledger (engine C++ build)) | | | | |
| #6286 | Import Arc Data Export.md as Spaces and pinned items | skipped (Feature request for an Arc import) | | | | |
| #6288 | Make the opt-in shared Favorites setup discoverable | skipped (Feature and UX discoverability work) | | | | |
| #6292 | Vouch: decide how trust-list commands handle concurrent edits and re-runs before rewriting the writer | skipped (Trust-list design decision not settled by the issue) | | | | |
| #6293 | Land: measure the API cost before listing every open PR to find the ones sharing a head | skipped (Measurement of API cost, not a code bug) | | | | |
| #6316 | Land's gate runs about 340 jobs an hour: measure and cut the ones metadata workflows trigger | skipped (CI trigger tuning based on measurement) | | | | |
| #6349 | Capture: stranded frames on teardown, a pixel copy Capture Visible Page doesn't need, and request ordering at the clipboard | skipped (Cites crates/ardia-app/src/capture/visible_page.rs, which no longer exists on main) | | | | |
| #6375 | Space/profile/sidebar ignores intensity slider and slider cannot be dragged | skipped (GPUI slider drag on Linux, visual and live check needed) | | | | |
| #6403 | Command bar: open a new tab even when the address is already open | skipped (Owned by batch 1 ledger (feature request)) | | | | |
| #6410 | Shortcuts | skipped (macOS shortcut override, the bookmark binding is likely a Chromium accelerator (engine), not verified) | | | | |

## Notes

- Several slice issues cite paths that no longer exist on main after the GPUI port (`apps/desktop/...`, `crates/ardia-app/src/capture/visible_page.rs`). Those reports need a refresh from their owners.
- The repo has no unit-test harness for `apps/browser` state code, so most TypeScript fixes could not get a regression test without adding tooling.
- Clone used: /tmp/ardia-work/batch7/repo (depth 1, main at 6ea6073). No branches or PRs were created.

## Log

- 2026-12-03: batch 7 triage done. 50 issues reviewed (bodies and open PRs checked). No pick met the criteria, so the batch is a shortfall of 20.

## Refill pool (candidates, not yet picked)

Unassigned, no open PR closes or names the issue, and no other ledger table lists it. Platform and effort criteria are not yet applied.

| Issue | Title | Status | Branch | PR | Test | Subagent |
| --- | --- | --- | --- | --- | --- | --- |
| #1065 | jumpy movement of the URL bar and the page | planned (refill) | | | | |
| #1073 | Devtools keyboard shortcuts not working | planned (refill) | | | | |
| #1089 | [perf] tab switching and closing takes over a second sometimes | planned (refill) | | | | |
| #1095 | Feature request: site routing rules (open matching URLs in a chosen profile) | planned (refill) | | | | |
| #1109 | ardia browse: per-site allowlist for agents using your logins | planned (refill) | | | | |
| #1121 | Option to change the size of sidebar tabs | planned (refill) | | | | |
| #1129 | Sidebar: two customizable buttons in the bottom corners, History by default (like Dia) | planned (refill) | | | | |
| #1156 | Microsoft Teams: sign-in tab keeps loading in a loop | planned (refill) | | | | |
| #1169 | Command bar: type / to list and run commands | planned (refill) | | | | |
| #1180 | Feature request: Add a management page for locally stored passkeys | planned (refill) | | | | |
| #1201 | [bug] [video] Sidebar is messed up and mostly unclickable v0.2.45 (109) | planned (refill) | | | | |
| #1235 | Checker Plus Banners | planned (refill) | | | | |
| #1271 | Optional Liquid Glass material for the floating sidebar | planned (refill) | | | | |
| #1322 | Profile switcher loses initials and narrow headers hide profile identity | planned (refill) | | | | |
| #1358 | 【Farewell Ardia】After checking the latest update, I found it only packed with useless bullshit features, while none of the classic functions I mentioned below have been fixed. I’ve decided to ditch this lousy Ardia browser. | planned (refill) | | | | |
| #1398 | Command bar suggestion text does not match the entry field size | planned (refill) | | | | |
| #1472 | T3 Code shows a generic icon for the Ardia project | planned (refill) | | | | |
| #1558 | Import: bring data over from Perplexity's Comet browser | planned (refill) | | | | |
| #1579 | Bookmarks: the address bar's bookmark button saves without letting me pick a folder | planned (refill) | | | | |
| #1633 | Optional full-display mode that uses the area beside the MacBook notch | planned (refill) | | | | |
| #1669 | Option to cycle the tab switcher (Ctrl+Tab) by tab position, not recent use | planned (refill) | | | | |
| #1799 | Top Apps: a setting for the tile size (smaller tiles, as Dia has) | planned (refill) | | | | |
| #1934 | Tabs: a setting for ⌘1–⌘9 to skip pinned tabs and count from the first tab below them | planned (refill) | | | | |
| #1972 | Engine modes, and WebKit pages that behave like Chromium pages | planned (refill) | | | | |
| #2082 | Linux: the rest of #1998's features: Zen spaces import, Report a Problem recording, translation | planned (refill) | | | | |
| #2138 | Windows: Ardia's play controls can't reach media in a cross-site iframe | planned (refill) | | | | |
| #2214 | Library sidebar: Media, Downloads, Profiles and History like Dia's Library | planned (refill) | | | | |
| #2242 | Linux: Chromium's own window frame draws a thick border around Ardia, with corners that don't match the window | planned (refill) | | | | |
| #2314 | Trackpad: pull down to refresh the page | planned (refill) | | | | |
| #2364 | when i paste a url and search enter it is changing the url and showing the old one | planned (refill) | | | | |
| #2407 | Windows: cover measurements can lag surfaces or remain blocked by missing callbacks | planned (refill) | | | | |
| #2433 | Lag when opening command bar with ⌘+T | planned (refill) | | | | |
| #2473 | CLI: move the remaining ardia commands to the Rust binary and ship it inside Ardia.app | planned (refill) | | | | |
| #2493 | Plugins: toolbar buttons with a shortcut that run a plugin command | planned (refill) | | | | |
| #2514 | Android: a cold start sometimes focuses the launch tray's field without asking for the keyboard | planned (refill) | | | | |
| #2564 | `ardia browse download` and `wait --download` are refused with wording that reads as a missing feature | planned (refill) | | | | |
| #2576 | Settings › Plugins: Install Plugin… from a folder, without the ardia command | planned (refill) | | | | |
| #2626 | Opt-in "full control" for the ardia command: allow the methods the token policy refuses | planned (refill) | | | | |
| #2649 | Air Traffic Control opens links in the last created window instead of the last active one | planned (refill) | | | | |
| #2703 | CLI: move the ardia command off Python to Rust, command by command | planned (refill) | | | | |
| #2759 | Linux: 'The strip is not owned by this window' uncaught rejection in shell logs | planned (refill) | | | | |
| #2812 | The ardia command acts like the person: trusted input, no automation tells, full reach, complex JS apps | planned (refill) | | | | |
| #2872 | Engine CLI policy: follow-ups from #2808's review | planned (refill) | | | | |
| #2906 | Sidebar auto-hides even with auto-hide turned off in Settings | planned (refill) | | | | |
| #2915 | Import on Linux: read through the shared TypeScript readers | planned (refill) | | | | |
| #2937 | Engines: an engine mode, seamless page switches, and engine behaviour as settings | planned (refill) | | | | |
| #3016 | Show a toast notification when a tab is pinned or unpinned (like Arc) | planned (refill) | | | | |
| #3281 | Fingerprinting: pages read the Mac's exact GPU model and real memory size | planned (refill) | | | | |
| #3365 | Share tabs across windows: the same tab live in two windows at once | planned (refill) | | | | |
| #3577 | Chromium settings: "Open new tabs next to the active tab" does nothing | planned (refill) | | | | |
| #3616 | Settings: a toggle to open files (file://) in WebKit | planned (refill) | | | | |
| #3790 | Engine tests and telemetry to fold into the next engine rebuilds: Linux WebUI trust predicates, Mac Safe Storage outcomes | planned (refill) | | | | |
| #3860 | Windows: keep tabs with a running download from being slept | planned (refill) | | | | |
| #3916 | Hover scroll hold: the real-clock replay tests fail when the Mac is busy | planned (refill) | | | | |
| #4309 | Icon picker: list every SF Symbol the running macOS has, searchable by keyword | planned (refill) | | | | |
| #4477 | All windows' page content goes black mid-session; only quitting Ardia recovers (0.2.48) | planned (refill) | | | | |
| #4608 | Windows: Sync no longer available in 0.2.49 | planned (refill) | | | | |
| #4755 | iPhone: page loading screen feels slow and not smooth next to other iOS browsers | planned (refill) | | | | |
