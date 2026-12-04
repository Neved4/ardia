# Issues taken (batch 8)

Target: ardia-browser/ardia (upstream main). Fork: Neved4/ardia. Goal: 20 PRs, one issue each, with a regression test where feasible.

Pool: /tmp/ardia-triage/slice-8.txt (50 open issues). Clone: /tmp/ardia-work/batch8/ardia (depth 1, main at 6ea6073).

Selection rules: a concrete code-level bug reproducible by reading the code, low effort, no Windows, Android, iOS, macOS/GPUI UI, visual, C++ engine build, or feature work. No open PR closes any slice issue (checked against the open PR list). No slice issue overlaps batch 1 or batch 2 except #6425, #6432 and #6439, which are batch 1 skipped rows and are not picked here.

Status values: planned, taken, PR open, skipped (reason).

Result: 0 of 20 qualify. The slice is almost entirely platform-specific. The shortfall is recorded below instead of padding the list.

| Issue | Title | Status | Branch | PR | Test | Subagent |
| --- | --- | --- | --- | --- | --- | --- |
| #6412 | Picture-in-Picture: the PiP window slides to the screen edge when the Gmail file picker opens | skipped (macOS UI, needs visual check) | | | | |
| #6425 | Scroll stutter after Ctrl F (find in webpage) | skipped (macOS perf, visual; batch 1 skipped) | | | | |
| #6432 | Open a local terminal in an Ardia tab | skipped (feature; batch 1 skipped) | | | | |
| #6439 | Top Apps ring: follow-ups from the resize flicker fix | skipped (GPUI visual; batch 1 skipped) | | | | |
| #1249 | Windows: the app's animations are missing or wrong | skipped (Windows, visual) | | | | |
| #1289 | Automatic Picture-in-Picture triggers too aggressively; add settings | skipped (feature request) | | | | |
| #1314 | Windows: Settings picture tiles, command bar shadow corners, blank frame | skipped (Windows, visual) | | | | |
| #1318 | Windows: a later tab's page was blank (not reproduced) | skipped (Windows, not reproduced) | | | | |
| #1425 | Windows engine: private windows share a session, Split View, Chromium bump | skipped (Windows, C++ engine build, feature) | | | | |
| #1433 | iOS: pull down to refresh a page | skipped (iOS, feature) | | | | |
| #1434 | iOS: soft-select a suggestion into the search bar | skipped (iOS, feature) | | | | |
| #1435 | iPhone Duo: logo and pages aren't centred | skipped (iOS, visual) | | | | |
| #1437 | iOS: dark mode pages flash light mode first | skipped (iOS, visual) | | | | |
| #1462 | iOS: create spaces and pin sites without a Mac | skipped (iOS, feature) | | | | |
| #1487 | Settings: AppKit-style controls should follow the macOS accent colour | skipped (macOS UI, visual, feature-like) | | | | |
| #1489 | iOS: translucent bottom bar | skipped (iOS, visual) | | | | |
| #1516 | Windows: import Arc and Zen spaces, Firefox and Zen passwords | skipped (Windows, feature) | | | | |
| #1520 | Windows: inline completion, Translate, intro, tab pictures have no Windows version | skipped (Windows, feature) | | | | |
| #1521 | Windows: Sync and the live Calendar | skipped (Windows, feature) | | | | |
| #1567 | iOS: support the 1Password extension | skipped (iOS, feature) | | | | |
| #1568 | iOS: sign in with an Apple Account on apple.com | skipped (iOS, feature) | | | | |
| #1575 | Windows: Sync through a shared folder | skipped (Windows, feature) | | | | |
| #1586 | iOS: install Chrome Web Store and Firefox add-ons | skipped (iOS, feature) | | | | |
| #1627 | iPhone: search and page menu open as separate sheets | skipped (iOS, visual) | | | | |
| #1654 | Windows: views take the shared prop types | skipped (Windows, refactor) | | | | |
| #1659 | Windows: ARDIA_TEST counts with any custom data folder | skipped (Windows) | | | | |
| #1663 | Windows engine: CDP and engine test keys need the same test-instance rule | skipped (Windows, C++ engine build) | | | | |
| #1668 | Windows: second parity walk on one build | skipped (Windows, not a code defect) | | | | |
| #1674 | Support Nextcloud sync between Mac and iOS | skipped (feature) | | | | |
| #1692 | Windows: a tab switch can take the keyboard from a sidebar or command bar field | skipped (Windows) | | | | |
| #1730 | Windows branch: bring in main's theme looks | skipped (Windows, visual) | | | | |
| #1758 | Windows: Find in page uses the app's find bar | skipped (Windows, feature) | | | | |
| #1830 | Windows branch: merge main's Minimalism mode | skipped (Windows, feature) | | | | |
| #1863 | Pop-up windows show about:blank in their origin strip | skipped (Mac and Windows UI, visual; Windows part excluded) | | | | |
| #1868 | Windows: no clickable view may rest under a non-zero transform | skipped (Windows) | | | | |
| #1873 | Windows: unrounded corners on page card | skipped (Windows, visual) | | | | |
| #1916 | Mac: an app-link prompt can launch for a page kept in the back/forward cache | skipped (fix in engine/ardiacore ObjC; needs Chromium build) | | | | |
| #1929 | Android device tests: SearchTrayTest throws off the main thread | skipped (Android) | | | | |
| #1971 | Linux and Windows: native-style window buttons | skipped (feature, visual) | | | | |
| #1993 | Mac: Memory Saver can discard a page with unsaved beforeunload work | skipped (engine C++/ObjC; needs Chromium build) | | | | |
| #2025 | iPhone Duo: tab switching in landscape leaves the strip empty | skipped (iOS, visual) | | | | |
| #2034 | Windows: UX issues from the first clean Windows 11 walk | skipped (Windows, visual) | | | | |
| #2050 | Windows Memory Saver: pages in use the engine can't see yet | skipped (Windows, C++ engine build) | | | | |
| #2080 | Settings pop-up menus open beside the button instead of over it | skipped (macOS UI, visual, enhancement) | | | | |
| #2109 | Windows 11: App Control blocks Ardia from starting | skipped (Windows) | | | | |
| #2129 | Windows: a Peek card's top corners are square | skipped (Windows, visual) | | | | |
| #2151 | Mac: a blocked site can still autoplay in five ways | skipped (needs Mac repro; main fix is an engine patch under engine/) | | | | |
| #2176 | Input to tabs in the windows sometimes gets blocked (v0.2.46) | skipped (Mac GPUI, no repro from code) | | | | |
| #2194 | Windows launch guard: settle a start when the app is ready | skipped (Windows) | | | | |

## Shortfall

- Picks: 0 of 20. Nothing was branched, pushed, or opened as a PR.
- Most common skip reasons: Windows (about 25 rows), iOS (about 12), macOS UI or visual (about 8), Android (1), needs a Chromium engine build (#1425, #1663, #1916, #1933, #1993, #2050), and feature requests.
- #2151 is the closest. Its page script part (`crates/ardia-engine/src/page_script.js`) could be tightened without an engine change, but the issue asks for a Mac run first, and the complete fix is an engine patch.

## Log

- 2026-12-03: batch 8 triaged from slice-8 against the clone at 6ea6073. Checked open PRs (none close a slice issue) and batch 1/2 ledgers (no picks overlap).

## Refill pool (candidates, not yet picked)

Unassigned, no open PR closes or names the issue, and no other ledger table lists it. Platform and effort criteria are not yet applied.

| Issue | Title | Status | Branch | PR | Test | Subagent |
| --- | --- | --- | --- | --- | --- | --- |
| #1066 | oh, the duplicates, as you can see i was on the right spot from the beginning. | planned (refill) | | | | |
| #1079 | Feature request: Dev "tools" around Ardia | planned (refill) | | | | |
| #1091 | Support macOS platform-policy loading in ArdiaCore | planned (refill) | | | | |
| #1100 | New-tab bar opens over a link's tab while it is still about:blank and stays after it loads | planned (refill) | | | | |
| #1110 | Hidden top tabs: the reveal area is about 1 px tall, so bringing tabs back feels glitchy | planned (refill) | | | | |
| #1122 | Auto-hide sidebar: resizing is clunky and the reveal is too quick on a fast swipe | planned (refill) | | | | |
| #1130 | Video drops frames on displays above 60 Hz | planned (refill) | | | | |
| #1158 | Peek: back and forward buttons to move between links opened in a Peek | planned (refill) | | | | |
| #1171 | Address bar: option to centre the URL | planned (refill) | | | | |
| #1186 | [bug] 0.2.44 and 0.2.45 crash nightly | planned (refill) | | | | |
| #1211 | when typing url in searchbar(floating window), alawys goes to google first instead of autofill | planned (refill) | | | | |
| #1243 | CLI: support Hermes Agent skill installation and caller identification | planned (refill) | | | | |
| #1291 | Feature Request: Show downloaded files in a floating list blending into the sidebar on hovering over the Downloads icon (Arc-style) | planned (refill) | | | | |
| #1331 | Screen sharing: use Chrome's own picker by default; Share This Tab Instead already runs on Chrome's delegate | planned (refill) | | | | |
| #1359 | 【Farewell Ardia】After checking the latest update, I found it only packed with useless bullshit features, while none of the classic functions I mentioned below have been fixed. I’ve decided to ditch this lousy Ardia browser. | planned (refill) | | | | |
| #1404 | [Feature Request] Configurable fixed rows for Top Apps in the sidebar | planned (refill) | | | | |
| #1497 | ⌘Z undoes tab actions, like Arc: moving a tab, closing it, moving it to another space | planned (refill) | | | | |
| #1560 | ⌘S lags after an Arc import: every space's sidebar stays mounted, and the slide re-walks it every frame | planned (refill) | | | | |
| #1581 | Bookmarks manager: folders in the left-hand tree can't be dragged | planned (refill) | | | | |
| #1634 | Add app-only interface size controls for larger text and browser chrome | planned (refill) | | | | |
| #1703 | Latest release Version 0.2.46 (117) has scroll lag. | planned (refill) | | | | |
| #1853 | PiP: no resize cursor at the corners, flicker while resizing, and pausing hides the window | planned (refill) | | | | |
| #1938 | Auto PiP: swiping between macOS Spaces ends a video's full screen, and a full-screen window on another Space never pops out | planned (refill) | | | | |
| #1982 | Linux CLI: discovered endpoints look for the control socket outside the data directory | planned (refill) | | | | |
| #2097 | App crashes ~3 seconds after launch | planned (refill) | | | | |
| #2143 | Fullscreen video on a secondary display is stuck in a black fullscreen Space after Mission Control (F3); only replugging the display recovers | planned (refill) | | | | |
| #2221 | Tabs take several seconds to open or close on recent nightlies | planned (refill) | | | | |
| #2243 | Overlapping of URL Bar when in Split Window | planned (refill) | | | | |
| #2335 | Windows: extensions see one app window as several Chromium windows, none focused | planned (refill) | | | | |
| #2383 | Windows arm64: a click sent right after a new or woken page paints is sometimes lost (1 in 50) | planned (refill) | | | | |
| #2408 | Settings: selected section can differ from content while pane data loads | planned (refill) | | | | |
| #2436 | Bangs can shadow custom search engines' own bang mappings | planned (refill) | | | | |
| #2474 | Android phone app: the deck's grid | planned (refill) | | | | |
| #2495 | Plugins on Linux and Windows | planned (refill) | | | | |
| #2516 | Plugins: tab groups headed by a plugin page | planned (refill) | | | | |
| #2567 | First-party plugins live in ardia-browser/plugins, mounted here as a submodule | planned (refill) | | | | |
| #2600 | Notifications: nothing records whether Chrome's notifications reach the hub or what macOS lets Ardia show | planned (refill) | | | | |
| #2630 | File drops on Mac: record refused file drags and page drop-type changes | planned (refill) | | | | |
| #2661 | Translate this page: record the step reached and a coarse reason when it fails (data for #1177) | planned (refill) | | | | |
| #2727 | Dark mode makes sidebar unreadabe | planned (refill) | | | | |
| #2785 | Auto picture-in-picture opens while the window is still visible (overlay apps count as covers) | planned (refill) | | | | |
| #2837 | Main's checks fail: consent-reach finds a new GitHub live folder counter without a consent token | planned (refill) | | | | |
| #2873 | Linux: imported history older than 90 days is dropped (keep-old-history isn't set) | planned (refill) | | | | |
| #2907 | Crunchyroll: video won't play, error KAT-6005 | planned (refill) | | | | |
| #2919 | Windows: quit never ends while Chromium's "Profile error occurred" box is up | planned (refill) | | | | |
| #2948 | Developer Mode: remove the core feature once the plugin covers it | planned (refill) | | | | |
| #3167 | Split View: a quick way to detach a page back into its own tab | planned (refill) | | | | |
| #3301 | Release notes: 0.2.47 before-and-after film | planned (refill) | | | | |
| #3376 | Linux: Esc doesn't leave a page's full screen, and a tab can stay stuck in it | planned (refill) | | | | |
| #3578 | Chromium settings: turning off "Enable quick page link copying with ⌘+Shift+C" does nothing | planned (refill) | | | | |
| #3666 | Windows: Report a Problem can't attach files or record (no native ArdiaReport module) | planned (refill) | | | | |
| #3797 | Chromium Copy Link Address, page drags and Android tile copies skip tracker stripping | planned (refill) | | | | |
| #3878 | Linux CI: acceptance self-test's content-blocker bridge often never reports ready ('bridge not ready') | planned (refill) | | | | |
| #3919 | Mac: with the tab sidebar collapsed, the window buttons cover the sidebar button and Back | planned (refill) | | | | |
| #4321 | iPhone: the Auto-Open Keyboard launch panel never counts as presented | planned (refill) | | | | |
| #4488 | Windows/Linux: shortcuts follow the key's US position, not the keyboard layout (Colemak, Dvorak) | planned (refill) | | | | |
| #4625 | iPad: an option to turn off the border around the page | planned (refill) | | | | |
| #6465 | Prebuilt engine rows for mac-arm64 95193fbdf9dc | planned (refill) | | | | |
