# Issues taken (batch 6)

Target: ardia-browser/ardia (upstream main). Fork: Neved4/ardia. Goal: 20 PRs, one issue each, with a regression test where feasible.

Pool: /tmp/ardia-triage/slice-6.txt (50 open issues). Checked 2026-12-03 against main at 6ea6073 (shallow clone in /tmp/ardia-work/batch6/clone).

Selection result: 0 of 20 qualified. No PR was opened. Every slice issue was read against the code or its issue body and skipped, with the reason in the Status column. Picks are not padded.

Status values: planned, taken, PR open, skipped (reason).

| Issue | Title | Status | Branch | PR | Test | Subagent |
| --- | --- | --- | --- | --- | --- | --- |
| #3267 | Passkey save sheet: "Save in Ardia Passkeys" shows a blank placeholder icon | skipped (macOS UI, visual) | | | | |
| #3278 | Ratchet: launch.tasks.event:topLayout reads 44 quiet against a ceiling of 42 | skipped (perf measurement, needs perflab) | | | | |
| #3290 | Address bar not displaying correctly in top bar | skipped (visual, macOS UI) | | | | |
| #3315 | Plugins: stop an on-demand plugin's host after an idle period | skipped (feature request) | | | | |
| #3332 | File menu: "Open Links from Other Apps in …" is a settings switch, not a File command | skipped (macOS/GPUI menu UI) | | | | |
| #3340 | Linux: dragging a tab in the sidebar moves the whole window instead of the tab | skipped (Linux Wayland GUI, needs Linux run) | | | | |
| #3344 | Browser process uses ~6 MB more with 10+ tabs in 0.2.48 than in 0.2.47 | skipped (perf measurement) | | | | |
| #3346 | Right-click menu: Translate Page and Translate Selection | skipped (feature request) | | | | |
| #3382 | Plugins: a community catalogue to find and install plugins | skipped (feature request) | | | | |
| #3388 | Full-screen video: clicking a paused video doesn't play it | skipped (already in batch 2, #3388 in /tmp/issues-taken2.md) | | | | |
| #3405 | Right-click on some links selects a word and shows no link items | skipped (engine context menu, C++ build, visual) | | | | |
| #3407 | UI: Make address loading glow optional | skipped (feature request) | | | | |
| #3435 | Linux: window buttons on the left disappear while the sidebar is hidden | skipped (Linux visual, needs run) | | | | |
| #3442 | Linux CI: acceptance self-test flakes on CDP connect timeout | skipped (CI flake; apps/linux not in this checkout) | | | | |
| #3465 | History and Bookmarks: arrow-key cursor row not announced to screen readers | skipped (a11y fix needs screen-reader check, no test harness for it) | | | | |
| #3472 | Command Line: after Update…, stop the previous version's daemon | skipped (CLI lives outside this checkout; needs CLI release) | | | | |
| #3554 | Support Video Upscaling on Linux | skipped (feature request) | | | | |
| #3558 | Linux: flat brown frame painted before the UI | skipped (visual, Linux) | | | | |
| #3565 | logging in with google crashes the browser | skipped (Windows only) | | | | |
| #3604 | Control pill: let it move off the bottom of the page | skipped (feature request) | | | | |
| #3607 | Linux: a setting to turn off hardware acceleration | skipped (feature request) | | | | |
| #3608 | Low Power Mode: Ardia drops to 60 Hz on ProMotion Macs | skipped (macOS native, needs Mac build) | | | | |
| #3632 | Sidebar and top strip scrolling with 500 tabs isn't smooth at 120 Hz | skipped (perf, needs benchmark) | | | | |
| #3642 | Linux Flatpak: extensions can't reach desktop apps over native messaging | skipped (Flatpak sandbox, needs Linux run) | | | | |
| #3643 | Linux Flatpak: Settings can't make Ardia the default browser | skipped (Flatpak sandbox behaviour, needs Linux run; desktop id already handled in crates/ardia-app/src/system_setup.rs) | | | | |
| #3667 | Move Today Tabs higher in the sidebar | skipped (UI layout change) | | | | |
| #3703 | Engine key: selector sets (linux,win) for series lines, layers and GN conditions | skipped (engine tooling, feature) | | | | |
| #3707 | Profiles: a separate default search engine for each profile | skipped (feature request) | | | | |
| #3731 | Agent vault follow-ups: repeat sign-in evidence, analytics cookies, safer reload | skipped (engine change) | | | | |
| #3773 | Switching back to a heavy tab waits 2-3 s for a fresh frame | skipped (engine compositor, C++ build) | | | | |
| #3784 | Engine hygiene: patch CI, pin watcher, engine equivalence guards (Track E) | skipped (engine umbrella, tracking issue) | | | | |
| #3828 | Fullscreen is denied in a tab while an ardia browse session holds it | skipped (page script and engine path, needs browser run to reproduce) | | | | |
| #3842 | Engine patches: refresh hunk offsets with the next engine build | skipped (needs engine build and publish) | | | | |
| #3845 | Checkpoint a tab's back/forward state before discarding it | skipped (engine, C++ build) | | | | |
| #3857 | Warn about extensions that keep the CPU busy (MV3 service workers included) | skipped (feature request) | | | | |
| #3863 | bingebrowse.net loads only sometimes unless Block Ads & Trackers is off | skipped (needs site repro and filter-rule decision) | | | | |
| #3872 | Linux: exclusive create and committed-file listing for documents in the engine host | skipped (apps/linux JS not in this checkout; native race) | | | | |
| #3873 | Busy tab watch: map a renderer to its tabs without the task-manager sampler | skipped (perf, engine C++) | | | | |
| #3880 | Agent sessions should be isolated in a per-task tab group | skipped (feature request) | | | | |
| #3896 | Sidebar: a nested 500-tab group's first open still has main-thread stalls | skipped (perf, needs benchmark) | | | | |
| #3945 | Tab text and icons look pixelated on my external monitor | skipped (visual) | | | | |
| #3948 | Profiles: change whether an existing profile shares data with another | skipped (feature request) | | | | |
| #3991 | Engine: Chromium or Helium upstream is ahead of our pins | skipped (automated engine pin bump) | | | | |
| #4007 | Linux (Fedora): pages glitch while scrolling | skipped (no repro details, Linux visual) | | | | |
| #4028 | Sync: track pin-applied URLs per tab copy for multi-window mirrored pins | skipped (real code defect in apps/browser/src/state/sync/pinnedApply.ts, but fix and two regression sequences are medium-to-high effort; best candidate for a later batch) | | | | |
| #4073 | High CPU usage | skipped (no reproduction details) | | | | |
| #4076 | Linux: UI lags when closing tabs | skipped (perf, Linux) | | | | |
| #4096 | Linux: Ctrl+Shift+C in focused docked DevTools should stay DevTools' Select an Element | skipped (engine C++ key handler, ac_linux_host.cc) | | | | |
| #4144 | pls fix the spotify widevine bug | skipped (DRM and engine, no repro details) | | | | |
| #4240 | Page translator missing | skipped (not reproducible by reading; depends on Chromium language settings and detection in apps/browser/src/state/site/translate.ts) | | | | |

## Notes

- Paths in several issues (apps/linux, apps/cli Python daemon, engine/ardiacore-linux) are not in the current checkout, so those issues could not be checked against code.
- The slice is mostly engine, perf, feature, visual, or platform-specific work. Shortfall: 20 required, 0 qualified.

## Log

- 2026-12-03: batch 6 triage done. Checked all 50 slice issues for overlap with batches 1 and 2 (only #3388 overlaps, batch 2). Checked open PRs in ardia-browser/ardia (300 open): none closes a slice issue. No PR opened.

## Refill pool (candidates, not yet picked)

Unassigned, no open PR closes or names the issue, and no other ledger table lists it. Platform and effort criteria are not yet applied.

| Issue | Title | Status | Branch | PR | Test | Subagent |
| --- | --- | --- | --- | --- | --- | --- |
| #1061 | PiP: snappier throws and stashing, and a clickable, draggable stash caret | planned (refill) | | | | |
| #1071 | 【Serious bugs】Never have I seen such an inefficient browser team like Ardia. | planned (refill) | | | | |
| #1087 | Theme: a Dia-style color palette picker with a toggle | planned (refill) | | | | |
| #1094 | Adding a split to top apps should create a new tab that is closable, not replace the pinned site. | planned (refill) | | | | |
| #1108 | Hide My Email when filling sign-up forms, like Safari | planned (refill) | | | | |
| #1119 | Fill logins from 1Password, Bitwarden and Proton Pass | planned (refill) | | | | |
| #1128 | A public roadmap on ardia.dev | planned (refill) | | | | |
| #1153 | Live folders: GitHub issues | planned (refill) | | | | |
| #1164 | Profile switcher: SF Symbols of different widths make a row's gaps uneven | planned (refill) | | | | |
| #1179 | Website content gets clipped after hiding the tab bar | planned (refill) | | | | |
| #1198 | add share as an action option upon right-click | planned (refill) | | | | |
| #1227 | PiP: separate minimize (keep playing) and close (pause) buttons, like Arc | planned (refill) | | | | |
| #1269 | A link's new tab shows a frame of the page's background colour (white on most sites) before the page | planned (refill) | | | | |
| #1316 | Collapsed groups: tabs under the name appear and disappear without animation | planned (refill) | | | | |
| #1351 | Report a Problem: pages hidden still records page-derived text and images in Ardia's own interface | planned (refill) | | | | |
| #1385 | Flaky speaker icon in front of tab titles reproducing audio | planned (refill) | | | | |
| #1465 | Sidebar: ⌘-drag a pane out of a split row to separate it | planned (refill) | | | | |
| #1506 | Downloads are much slower than in Helium (3.4 MB/s vs 30 MB/s, same Google Drive file) | planned (refill) | | | | |
| #1573 | Peek: Esc doesn't close a Peek of a Jira page (Jira's keyboard shortcuts keep the key) | planned (refill) | | | | |
| #1626 | Two-finger swipe over web page sometimes switches profiles instead of going back/fwd | planned (refill) | | | | |
| #1641 | Address bar providers: a link template without a keyword, as one row for what you type | planned (refill) | | | | |
| #1798 | Command bar: a soft blur around it and a more transparent background | planned (refill) | | | | |
| #1921 | Windows: Passthrough blur and noise have no effect | planned (refill) | | | | |
| #1966 | Linux CI: the acceptance self-test's stock Chromium sometimes doesn't accept its first DevTools connection within 5 s | planned (refill) | | | | |
| #2063 | Air Traffic Control: route links opened inside Ardia | planned (refill) | | | | |
| #2123 | Profile switcher: slightly bigger profile dots, like Zen's | planned (refill) | | | | |
| #2205 | web3:// pages don't open without a gateway | planned (refill) | | | | |
| #2238 | Linux: devSnapshotWindow can't capture a window, so agents and scripts can't see the shell around the page | planned (refill) | | | | |
| #2302 | Linux: a sidebar drag can follow the cursor, then snap back on release | planned (refill) | | | | |
| #2360 | Linux: AppImage on immutable distros can't authenticate to show the sync code, and reports a wrong password | planned (refill) | | | | |
| #2404 | Tidy Tabs: group by topic with an on-device Gemma model | planned (refill) | | | | |
| #2431 | Record how blocked pop-ups are handled (data for #2201) | planned (refill) | | | | |
| #2472 | Android phone app: switch to the redesign, one look on both phones | planned (refill) | | | | |
| #2486 | iPhone search: the address swipe's glide can overshoot, keeps running when the text changes, and swipes that scroll nothing are counted | planned (refill) | | | | |
| #2511 | Air Traffic Control rules don't sync between Macs | planned (refill) | | | | |
| #2549 | Dragging the sidebar's edge is sluggish: the edge trails the pointer and most frames are dropped | planned (refill) | | | | |
| #2574 | Windows: Ardia crashes in React Native's mount code (FabricUIManager Update for a missing view) during a quit | planned (refill) | | | | |
| #2622 | A background page (Daraz) pulls its tab and window back to the front 1–2 s after you switch away | planned (refill) | | | | |
| #2638 | Windows: move Hermes to 2611.x (bytecode 100, upstream sync) after the 2608.19001 pin | planned (refill) | | | | |
| #2692 | Android: switch between dynamic wallpaper colors and a custom scheme | planned (refill) | | | | |
| #2745 | [Feature Request] Option to sort group tabs by creation time (newest first) and match preview order | planned (refill) | | | | |
| #2799 | Windows: Can't select text in the address bar, it drags the window instead | planned (refill) | | | | |
| #2858 | Windows alpha: blank icons, onboarding site tiles glitch, import promises sign-ins it can't keep, no GitCafe pin | planned (refill) | | | | |
| #2897 | [Windows] Extension pop-ups not working, rendering glitches after GPU reset, and missing PWA support | planned (refill) | | | | |
| #2914 | Import on the Mac: read through the shared TypeScript readers | planned (refill) | | | | |
| #2936 | Engine: calls the engine-modes work needs (site data, WebKit passwords, WebKit extension state) | planned (refill) | | | | |
| #3013 | Top Apps: Close an app in a group with the middle-mouse click, with a close button or with a right-click | planned (refill) | | | | |
| #3256 | Plugins v2 SDK and host: non-blocking review follow-ups from #3217 | planned (refill) | | | | |
| #3364 | Windows: New Window and New Incognito Window in the taskbar jump list | planned (refill) | | | | |
| #3550 | Linux: update check fails with "Couldn't check" when GitHub's API rate limit is used up | planned (refill) | | | | |
| #3606 | Windows: option to hide the bookmark button, and show the top window strip only on hover | planned (refill) | | | | |
| #3764 | Extensions see only the active tab after launch: chrome.tabs omits lazily restored tabs | planned (refill) | | | | |
| #3834 | Pin Copy URL alongside Bookmark in the address bar | planned (refill) | | | | |
| #3902 | Open at login: an instance with its own data folder can change the installed Ardia's login item | planned (refill) | | | | |
| #4267 | Extension-created tabs and tab groups ignore 'Add new tabs: At the top' | planned (refill) | | | | |
| #4462 | Mac: after tiling by dragging to a screen edge, the window can't be dragged until another window is tiled | planned (refill) | | | | |
| #4600 | Linux: middle-clicking a tab does not close it | planned (refill) | | | | |
| #4739 | Windows: Google sign-in says "This browser or app may not be secure" | planned (refill) | | | | |
