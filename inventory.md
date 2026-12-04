# Bug inventory for ardia property tests

Base: origin/main 9feba75e6. Generated from `gh pr list --state merged` (fix/bug/regress search, capped at 1000 results) and `git log -i --grep=fix|bug|regress`.

Status values: covered by a test, already covered, or skipped with a reason. Every row is `unreviewed` until triaged.

| Ref | Area | Summary | Regression test present? | Status |
|---|---|---|---|---|
| PR #4 (b45e19e2b) | ? | Secure text fields no longer crash the app when focused or drawn | no | unreviewed |
| PR #9 (aa412d611) | ? | Dragging the empty sidebar under the tabs moves the window | no | unreviewed |
| PR #136 (d7d682450) | ? | Profiles that share data share their Top Apps, one live page each | no | unreviewed |
| PR #309 (bdb1bb1ac) | ? | Live folders: pick which repos a pull request folder shows | no | unreviewed |
| PR #375 (33de804c2) | ? | Full screen: no gray bar across the top after entering it | no | unreviewed |
| PR #380 (96b8c6e3e) | ? | Ardia for iPhone | no | unreviewed |
| PR #381 (6de2a532c) | ? | Air Traffic Control: send links from other apps into a tab group | no | unreviewed |
| PR #409 (903a7cce4) | ? | Live folders: the Completed list folds open on hover instead of popping in | no | unreviewed |
| PR #410 (3d28a3852) | ? | Sidebar: Tidy works on the tabs below it and leaves pins alone, as in Arc | no | unreviewed |
| PR #416 (8f87b80d8) | ? | Tabs: closing a tab goes back to the tab you used before it, as in Arc | no | unreviewed |
| PR #418 (db0c8020e) | ? | Live folders: hide a pull request from its row's hover button | no | unreviewed |
| PR #425 (31e50525a) | ? | Page drags work again and no longer freeze the page | no | unreviewed |
| PR #426 (6b5e940a9) | ? | Live folder tabs go back to their item's page like pinned groups do | no | unreviewed |
| PR #428 (ea46ea919) | ? | Full screen: the window slides under the revealed menu bar, with no bar beneath it | no | unreviewed |
| PR #431 (b0300194e) | ? | Live folders: with Show Completed off, a merged pull request's tab leaves the folder too | no | unreviewed |
| PR #549 (1e870d524) | ? | Extension side panel: keep each tab's panel alive when you switch tabs | no | unreviewed |
| PR #551 (23074ee58) | ? | Little Ardia: expanding mid-redirect no longer leaves the tab stuck on about:blank | no | unreviewed |
| PR #552 (6a0be1f77) | ? | Settings › Profiles: a row's hover follows the card's rounded corners | no | unreviewed |
| PR #584 (1e72c9336) | ? | Group panel: tabs keep when they were last used after Start fresh or a reopen | no | unreviewed |
| PR #622 (9637f635d) | ? | Linux support: an Aura host in Chromium, the apps/linux desktop app and prebuilt-engine CI | no | unreviewed |
| PR #679 (832e65c60) | ? | Profile switch: the card no longer waits for React to walk every profile's sidebar rows | no | unreviewed |
| PR #699 (e0c998ba9) | ? | Collapsed sidebar: hovering the edge doesn't open it while another app is in front | no | unreviewed |
| PR #730 (6e6c8df6b) | ? | Tabs moved to another window land where a new tab opens | no | unreviewed |
| PR #735 (fe7336e1b) | ? | Sidebar: a tab group's box is as tight below its last tab as above its header | no | unreviewed |
| PR #742 (95a7f8aad) | ? | Sidebar: clicking the address field on a New Tab page focuses its box when the ⌘L bar opens in the centre | no | unreviewed |
| PR #749 (1bfc3df43) | ? | Profiles: an emoji picker and names that save on click-away; Share in the page menu (⌥⌘S); iCloud shared folders | no | unreviewed |
| PR #771 (4fb0b413d) | ? | Peeked sidebar: the traffic lights work when the address bar is in the toolbar | no | unreviewed |
| PR #782 (e58c59bb1) | ? | Command bar: arrowing to a suggestion puts its text in the field | no | unreviewed |
| PR #803 (da8ac687f) | ? | Tabs: links from other apps can open first in the list | no | unreviewed |
| PR #811 (8b1768a10) | ? | PiP's Back to Tab from a split view goes to the video tab instead of bouncing back to the split | no | unreviewed |
| PR #813 (789617e6a) | ? | Sidebar on the right: the hidden sidebar's peek stays open while you browse tabs | no | unreviewed |
| PR #814 (f4855a9c9) | ? | CLI control: a service worker starting during an ardia session no longer crashes Ardia | no | unreviewed |
| PR #821 (0ea9f3d30) | ? | Swipe back and hold: the history list opens upward and slides like Dia's | no | unreviewed |
| PR #824 (90ad11709) | ? | Sidebar glass: Top Apps tiles share one glass pass, so pages scroll smoothly with the sidebar open | no | unreviewed |
| PR #837 (57393d613) | ? | Top strip: a scrolled strip clips at its start, a close keeps the next × under the pointer, split tabs click anywhere, icons unclipped | no | unreviewed |
| PR #838 (70f65c645) | ? | PiP: thrown into a corner, its curve nests inside the browser window's corner | no | unreviewed |
| PR #839 (65f34255c) | ? | Shared Top Apps: each profile that shares data picks whether its Top Apps are shared | no | unreviewed |
| PR #840 (066238771) | ? | Crashes: omnibox regex stall, the green button's submenus on macOS 27, low disk space, removed extensions | no | unreviewed |
| PR #841 (6d59d4491) | ? | Dashboard: Settings loads again, every query reads less, Performance trends, Replays filter builder, admin flag | no | unreviewed |
| PR #844 (3e0981fb3) | ? | Dashboard: follow-ups from #841's review (replay filters, Node 22.13 tests, trend previews, one schema proposal) | no | unreviewed |
| PR #880 (06b391eca) | ? | Sidebar: a click on a tab in view no longer scrolls the list after a profile page change | no | unreviewed |
| PR #885 (7ac27eb51) | ? | Website colour: read color(), lab(), lch(), oklab() and oklch() as the colours they are | no | unreviewed |
| PR #896 (faa728989) | ? | Passwords: a login already saved counts as saved, a scheme-less or //host CSV url saves under https, a failed edit says so | no | unreviewed |
| PR #924 (253990ddd) | ? | Vouch: pull requests come from vouched contributors | no | unreviewed |
| PR #928 (59867865f) | ? | PiP: let the window sit on any display, not only the one it opened on | no | unreviewed |
| PR #931 (15bc87179) | ? | App icon: the Dock shows the Default icon while macOS is set to Tinted or Clear | no | unreviewed |
| PR #932 (c62a22ef4) | ? | Keep the old page's frame through a same-site swap (no 60 ms blank) | no | unreviewed |
| PR #935 (e2b3bd5bb) | ? | Switching spaces that share a Top App no longer flashes its page | no | unreviewed |
| PR #940 (7fd4286f0) | ? | Tabs: the audio indicator holds for two seconds after the sound stops | no | unreviewed |
| PR #941 (722d847b6) | ? | Closing a window: the warning counts only the tabs that close with it | no | unreviewed |
| PR #945 (7c67764ab) | ? | Extension side panel: the panel's page takes keyboard focus when it opens | no | unreviewed |
| PR #974 (a53ab88d3) | ? | Collapsed group: keep the tabs opened from it under the header, with Arc's hide-on-click | no | unreviewed |
| PR #976 (c8cf33f3a) | ? | Sidebar player: a tab paused in the background gives up its card when another tab starts playing | no | unreviewed |
| PR #980 (976213a10) | ? | Import: Arc's first space names the untouched starter profile instead of leaving it "Personal" | no | unreviewed |
| PR #983 (b05e5d10c) | ? | WebKit tabs: 英数 and かな switch the input source | no | unreviewed |
| PR #986 (24e3bdbbf) | ? | Command bar: Google Maps for "maps", renamed tabs by name, typed links keep their #fragment | no | unreviewed |
| PR #988 (5f64fb5e5) | ? | Command bar: a tab a page opened never opens it over the site | no | unreviewed |
| PR #989 (c201c39ec) | ? | ⌘T: keep early typing when the app is busy | no | unreviewed |
| PR #990 (c47d1de31) | ? | Windows: window switchers see each window's title, not "Ardia" | no | unreviewed |
| PR #991 (919ee3a3a) | ? | Paste: a window that becomes key again after another app hands focus back keeps its key epoch | no | unreviewed |
| PR #992 (6c9860b08) | ? | Little Ardia: fit the display the window really lands on, keep the saved size | no | unreviewed |
| PR #1005 (a8dd4b837) | ? | Copy Diagnostics: pointer history, press-loop state and swallowed-click record | no | unreviewed |
| PR #1007 (f431b6ccc) | ? | Paste: record why a paste is refused (paste_refused telemetry) | no | unreviewed |
| PR #1009 (117eb658c) | ? | Sidebar: rows keep their hover unless the command panel is really drawn over them | no | unreviewed |
| PR #1013 (bbc14b70f) | ? | Full screen: a window returns to full screen on the display it was on after a relaunch | no | unreviewed |
| PR #1014 (bff9f4b9b) | ? | Extension activate-then-discard: the window follows the tab the extension shows (stale close flag, and tabs of spaces that share data) | no | unreviewed |
| PR #1020 (80dd9f0f2) | ? | Window drag: macOS's own drag before macOS 27.2, paced to the display after | no | unreviewed |
| PR #1022 (882b2b474) | ? | History: keep imported history past 90 days and list up to 100,000 pages | no | unreviewed |
| PR #1024 (8c3c137ce) | ? | ArdiaCore: a tab opened from a link takes page focus when its view is first shown | no | unreviewed |
| PR #1030 (fb38e9b08) | ? | Engine: an occluded window keeps its page compositor and last frame, so a Space swipe shows the page at once | no | unreviewed |
| PR #1055 (f29a978ab) | ? | Profile switch: record the native swap time (swap_ms, profile_loaded, held_timed_out) | no | unreviewed |
| PR #1056 (5092741e7) | ? | Notifications: Ardia's web notifications keep showing and opening their tab after a site's service worker posts one | no | unreviewed |
| PR #1059 (4957c21f2) | ? | Telemetry: record Top Apps sharing counts at launch, on sync changes and when circles copy tiles | no | unreviewed |
| PR #1062 (125281172) | ? | Scroll benchmark: a pdf/trackpad case that records main-frame and draw rates for the PDF viewer and its content frame | no | unreviewed |
| PR #1070 (d31f9bfd7) | ? | Page drag: a failed drag ends at mouse-up, so ⌘-clicks after a moved one no longer burst into duplicate tabs | no | unreviewed |
| PR #1116 (5b98c3a1a) | ? | Ardia on Windows: the app with Chromium inside, pages in tabs, and an installer | no | unreviewed |
| PR #1151 (553d40b3b) | ? | Page card corners follow the native window radius | no | unreviewed |
| PR #1165 (4c9189c6e) | ? | ⌘W closes all Shift-selected sidebar tabs | no | unreviewed |
| PR #1176 (3909cd8fc) | ? | Polish sidebar tab groups | no | unreviewed |
| PR #1203 (4905ec083) | ? | Sidebar and page polish from a contributor: inline unread count, PiP icon, centered badges, new tab pill, status bubble flip | no | unreviewed |
| PR #1207 (a0698b413) | ? | Keep ⇧⌘C for Select an Element when DevTools has the focus | no | unreviewed |
| PR #1209 (3a8a85fbb) | ? | Sidebar: a closed tab's title no longer stays drawn over another row | no | unreviewed |
| PR #1216 (24e6287a7) | ? | Collapsed groups: keep the active tab visible after collapsing and switching away | no | unreviewed |
| PR #1219 (05697bc15) | ? | WebKit tabs: switching profiles no longer leaves the WebKit page covering the other profile's tabs | no | unreviewed |
| PR #1223 (e2293d740) | ? | Peek: links to other sites and new-tab links open a Peek by default | no | unreviewed |
| PR #1257 (f7bf1b878) | ? | WebKit pages: a click on the sidebar over the page no longer clicks the page | no | unreviewed |
| PR #1305 (eb51905fb) | ? | Windows: a modal holds the window's page windows until it closes | no | unreviewed |
| PR #1355 (d87e90c1d) | ? | ⌘T command bar: select the most recent tab, and arrow through tabs without typing their address | no | unreviewed |
| PR #1409 (4a2419e63) | ? | Windows engine: no Back to a blank page, the committed page in download events, Windows paths, engine suggestions | no | unreviewed |
| PR #1415 (0ed28d8a6) | ? | Keyboard Shortcuts: the recorder accepts Option-only shortcuts such as ⌥C | no | unreviewed |
| PR #1423 (97faf1094) | ? | Feedback: reports get a SeaweedFS store of their own, so replays can't fill it | no | unreviewed |
| PR #1438 (ec36ead53) | ? | iPhone: pages lay out above the bottom bar, and the bar waits for the find pane and the search tray | no | unreviewed |
| PR #1449 (973dc19ea) | ? | Clear button hover when dragging outside while pressed | no | unreviewed |
| PR #1452 (772718127) | ? | Picture in Picture: record why a floating video closes (close record, activation notes, counters, Copy Diagnostics line) | no | unreviewed |
| PR #1455 (995455e5c) | ? | Windows: a private session ends with its last private window; engine call arguments are wiped | no | unreviewed |
| PR #1456 (305b40cc9) | ? | Fix sidebar rename text alignment | no | unreviewed |
| PR #1469 (20efe2222) | ? | Capture…: ⇧⌘2 freezes the page and a drag copies that area as an image | no | unreviewed |
| PR #1470 (af6a8b4ae) | ? | Capture…: hovering outlines the block under the pointer and a click copies it | no | unreviewed |
| PR #1525 (a10eb30a3) | ? | Page menus outside a hosted tab no longer show "Open Link as ‹profile›" | no | unreviewed |
| PR #1537 (a750a33a5) | ? | Windows: a private window's refused hidden tab is made once its session opens | no | unreviewed |
| PR #1538 (de98ca769) | ? | Windows downloads panel: no reopening at launch, one row per download, a click in the page closes it | no | unreviewed |
| PR #1542 (1b0bc806f) | ? | Toolbar auto-hide: a mandatory scroll-snap feed no longer collapses the toolbar (Shorts, Reels) | no | unreviewed |
| PR #1543 (bc669c95c) | ? | Glass pinned tiles: the calendar countdown badge stays whole above the tile and its selection ring | no | unreviewed |
| PR #1555 (22022c072) | ? | Demo: four web shim bugs the Linux port already fixed in its copies | no | unreviewed |
| PR #1583 (747d2b719) | ? | Tabs on top: the strip gets the sidebar's tab menu and its open and recently closed tabs menu | no | unreviewed |
| PR #1618 (5013a309e) | ? | Media card: follow a site's own position and correct ignored seeks | no | unreviewed |
| PR #1677 (48de94580) | ? | Windows: second parity walk on one build, and three Mac words leave Settings | no | unreviewed |
| PR #1702 (ead19b141) | ? | Windows parity table: the rows say what was seen on d83398e1f (Tour, Open at login, #1691, #1686) | no | unreviewed |
| PR #1725 (df36d8c5e) | ? | Extensions: a secondary profile keeps its pinned icons after a relaunch | no | unreviewed |
| PR #1732 (b334e1ebe) | ? | Windows: merge main's theme looks, with the Windows chrome kept | no | unreviewed |
| PR #1734 (eafd071da) | ? | Demo: fix animation, palette and stationary-pointer regressions | no | unreviewed |
| PR #1739 (1bb8f8883) | ? | ardia browse: an agent starts in the background and never takes the user's tab on its own | no | unreviewed |
| PR #1741 (cee03ced7) | ? | Full screen: pop-ups open over the full-screen window, not on another desktop | no | unreviewed |
| PR #1744 (60ba06ffd) | ? | Live folders: the Repositories submenu stays open while you pick repos | no | unreviewed |
| PR #1771 (d67ebf9e8) | ? | Tabs on top: another profile's tabs no longer flash in during a window zoom | no | unreviewed |
| PR #1791 (0614df279) | ? | Auto-hide sidebar: shown while no page is open, as in Arc | no | unreviewed |
| PR #1795 (a31d3fa0f) | ? | Import: the default search engine comes over from Arc and other Chromium browsers | no | unreviewed |
| PR #1804 (fb7e9019e) | ? | Site panel: show Manage on the Extensions header | no | unreviewed |
| PR #1816 (15154e29e) | ? | Hidden sidebar: the pointer stops at a screen edge another display shares, so the peek opens | no | unreviewed |
| PR #1831 (8bef6a5a7) | ? | Windows: merge main's Minimalism mode, Hide anything and Reading mode | no | unreviewed |
| PR #1837 (e445fd900) | ? | Little Ardia: a new window opens centred in the screen's visible area | no | unreviewed |
| PR #1861 (fbfca3619) | ? | Onboarding: the theme preview's sidebar shows the window's real gradient, not a muddy brown | no | unreviewed |
| PR #1869 (3074e2dbd) | ? | feat(linux): Ardia on Linux, the community port merged onto main with Mac parity | no | unreviewed |
| PR #1872 (59dd9ec9f) | ? | Windows: the sidebar no longer draws off where its buttons respond after docking mid-peek | no | unreviewed |
| PR #1875 (507497671) | ? | Downloads: a separate quick click reopens the panel | no | unreviewed |
| PR #1877 (c92a545e0) | ? | Windows: a gradient brush that fails switches its layer to the striped fallback | no | unreviewed |
| PR #1894 (82847d451) | ? | Page keeps the keyboard after the command bar closes or a tab switch | no | unreviewed |
| PR #1895 (4110d32f5) | ? | ardia CLI: a click behind a modal dialog fails instead of clicking through it | no | unreviewed |
| PR #1906 (274221f2c) | ? | Little Ardia: a link from another app no longer brings the main window forward | no | unreviewed |
| PR #1918 (d8ab54600) | ? | Windows passwords: Sync's login read lists every login or fails; Settings keeps what it can read | no | unreviewed |
| PR #1928 (8f1269f05) | ? | Remove the Spotify FairPlay bridge | no | unreviewed |
| PR #1937 (3d6f68b14) | ? | Clear Browsing Data: keep the dialog open when deletion fails | no | unreviewed |
| PR #1953 (8d4f6bc54) | ? | Launch timing: record Chromium's startup, the AppKit launch marks and whether a login item or the user started the launch | no | unreviewed |
| PR #1957 (2c3614e62) | ? | Windows dialogs: a cancel reaches the dialog at once, and the held-dialog checks wait for it to settle (#1956) | no | unreviewed |
| PR #1959 (a5620974b) | ? | Windows: a pop-up's requests reach its opener only in the same profile | no | unreviewed |
| PR #2007 (40229febb) | ? | Sidebar: a long tab list scrolls without dropped frames with the pointer on its rows | no | unreviewed |
| PR #2010 (e945077b6) | ? | iPhone search: the panel grows out of the bar's pill and shrinks back into it | no | unreviewed |
| PR #2092 (a781baa72) | ? | Tabs on top: match the auto-hide toolbar to the selected tab | no | unreviewed |
| PR #2103 (e89c16ff5) | ? | Windows: reopening Ardia no longer crashes, a failed start says why, and a stuck profile recovers | no | unreviewed |
| PR #2133 (123cf26e0) | ? | Windows self-check: a requested about:blank stays about:blank through a download | no | unreviewed |
| PR #2150 (eb217182d) | ? | Issues say who is working on them: /take, /drop, already-claimed and a 5-day expiry | no | unreviewed |
| PR #2168 (df0413ef5) | ? | Peek: Genie open and close on a native stage, seamless Open as Tab | no | unreviewed |
| PR #2171 (8eeee8890) | ? | Streaming sites: Audible opens in WebKit, so its cloud player plays | no | unreviewed |
| PR #2178 (4072410c5) | ? | Windows: a window never flashes white before its first frame | no | unreviewed |
| PR #2181 (dbe300cf7) | ? | Sync: bookmark folders, ranks and idle history no longer do quadratic work | no | unreviewed |
| PR #2182 (7f12b7c52) | ? | Extension buttons and Live folders stop repeating requests, scans and writes | no | unreviewed |
| PR #2185 (eb7e5483f) | ? | Store memos keep no old records, so the idle trim stops the 40 s sidebar freezes | no | unreviewed |
| PR #2218 (ef8a92c5a) | ? | Windows: pop-up menus run on their own thread, so other windows keep loading | no | unreviewed |
| PR #2232 (63d3c9b7e) | ? | Closing a window keeps the pinned tabs and folders of the profiles it hands to the open one | no | unreviewed |
| PR #2247 (a4f17c0af) | ? | Sync: remove a deleted profile or an old device from every device's list | no | unreviewed |
| PR #2277 (6c5ab4dec) | ? | WebKit tabs: a text field keeps its focus when you switch away and back | no | unreviewed |
| PR #2290 (9326045e8) | ? | Endpoint Verification syncs again: getContextInfo answers with the device's context | no | unreviewed |
| PR #2321 (2071c7a96) | ? | Command bar: a bookmark is found by its name even when the page is in history | no | unreviewed |
| PR #2330 (8a07d45b4) | ? | Sidebar: a mouse wheel scrolls the auto-hidden sidebar again, a regression from 573d939 | no | unreviewed |
| PR #2343 (34b974851) | ? | Linux sidebar: tabs reorder in every space, not only the one the window opened in | no | unreviewed |
| PR #2356 (b3656ac7b) | ? | Sidebar: collapse bookmarks from a visible Space header | no | unreviewed |
| PR #2359 (2c2261d27) | ? | feat(omnibox): copy a suggested page's full URL from the command bar | no | unreviewed |
| PR #2369 (63f70074c) | ? | Edit: ⌥⇧⌘V pastes and matches style, as on the rest of macOS | no | unreviewed |
| PR #2442 (c54eb6cb8) | ? | Windows: helper-process crashes are reported, from Crashpad's minidumps | no | unreviewed |
| PR #2444 (3f2dd7ef6) | ? | Windows: the launch log and the reopen check say what a quit wrote and how long each write took | no | unreviewed |
| PR #2446 (ef734a517) | ? | Tabs: a tab that hasn't painted yet keeps the profile color background | no | unreviewed |
| PR #2450 (6552b4ad2) | ? | Sync: a removal deletes what existed when it was asked for, once | no | unreviewed |
| PR #2455 (8305ab32f) | ? | Telemetry consent: one consent period per change, stamped native events, and a baseline of known sites | no | unreviewed |
| PR #2476 (2ddcf5d44) | ? | Windows: a launch that meets a quitting Ardia is never lost (#2441) | no | unreviewed |
| PR #2487 (558f74cab) | ? | Linux: the page stays drawn while the hidden toolbar peeks over it | no | unreviewed |
| PR #2489 (86da8f44e) | ? | Import: a bookmarks HTML file keeps its folders outside the bookmarks bar | no | unreviewed |
| PR #2490 (a39a0275e) | ? | Command bar: an address with a space after its host opens instead of searching | no | unreviewed |
| PR #2501 (3043ac26b) | ? | iPhone release: a read App Store Connect answers with a server error is asked again | no | unreviewed |
| PR #2502 (9bbed6b3e) | ? | Tab switch: the New Tab field no longer comes back over the page when Ardia is busy | no | unreviewed |
| PR #2510 (016065be2) | ? | Little Ardia: closing it after you left Ardia and came back keeps you in Ardia | no | unreviewed |
| PR #2515 (510187711) | ? | Engine: an occluded window lets its page's kept frame go after 10 minutes or under memory pressure | no | unreviewed |
| PR #2521 (8980a75aa) | ? | Linux: switching away from a New Tab no longer leaves it over the page | no | unreviewed |
| PR #2524 (80384b50c) | ? | Windows: an unhandled rejection's frame says where it comes from, and the site controls stop throwing on a missing blocker | no | unreviewed |
| PR #2530 (ff3b6efa9) | ? | Plugin host: settings, commands, page tabs, a sandboxed helper, hooks and tools | no | unreviewed |
| PR #2551 (27968a083) | ? | Build: the app compiles with Xcode 26 again | no | unreviewed |
| PR #2553 (75495483d) | ? | Engines: YouTube TV opens in WebKit from the first visit | no | unreviewed |
| PR #2558 (682293d37) | ? | Import: a bookmark with an empty name keeps it empty | no | unreviewed |
| PR #2584 (fb6156c80) | ? | Profiles: badge letters and emoji sit on the circle's center | no | unreviewed |
| PR #2588 (41cbbd1e7) | ? | Settings: Linux and Windows draw every sidebar icon, all Phosphor Fill | no | unreviewed |
| PR #2590 (5d4b96a26) | ? | Sync: a cycle that holds back many keys no longer overflows the stack | no | unreviewed |
| PR #2617 (88a136d87) | ? | Sync: a loaded scope's maps are new objects, so Hermes on Windows no longer crashes on a large history | no | unreviewed |
| PR #2618 (81e924fd0) | ? | Command bar: each route of a hash-routed site (Roam #/app/…) is its own page | no | unreviewed |
| PR #2639 (3ed608889) | ? | Windows: pin Hermes to 0.0.0-2608.19001-e8893e62 | no | unreviewed |
| PR #2651 (01325361c) | ? | iPhone, Reduce Motion: the tabs open and close with a fade and no blank card | no | unreviewed |
| PR #2667 (843ab56a3) | ? | iPhone tabs handover: one deadline for a late picture, and an overtaken card open no longer undoes navigation | no | unreviewed |
| PR #2699 (70eb2a38a) | ? | Official plugins are offered in Settings › Plugins and in onboarding, one click from installed | no | unreviewed |
| PR #2708 (677d3d2f2) | ? | Sidebar: a click that drifts a few points stays a click, so rows and group headers no longer flicker | no | unreviewed |
| PR #2713 (de696f1e7) | ? | Settings: Back and Forward return to where each page was scrolled | no | unreviewed |
| PR #2715 (9ba02afc9) | ? | Little Ardia: no profile button when the switcher shows Nothing | no | unreviewed |
| PR #2724 (43bdfca3b) | ? | Command Line plugin follow-ups: row icon, older-ardia wording, and an install that can't save reports it | no | unreviewed |
| PR #2726 (9064b9e97) | ? | Window buttons: hidden while off the window, so they never stay over the page | no | unreviewed |
| PR #2734 (6e290076e) | ? | Sidebar: Arc's drag and drop: a drop line, split by dropping on a row, a see-through ghost | no | unreviewed |
| PR #2735 (58b18313e) | ? | Linux: Settings and Import windows lose the Helium logo in their corner | no | unreviewed |
| PR #2738 (589e59849) | ? | Linux sidebar header: no profile name, back, forward and refresh at the right edge like the Mac | no | unreviewed |
| PR #2739 (adf4ed8de) | ? | Linux: peeking the hidden sidebar no longer flashes the page white | no | unreviewed |
| PR #2744 (d2d07f95d) | ? | Android: iPhone redesign, drawn menus, and Browse for Me | no | unreviewed |
| PR #2747 (e07c5070c) | ? | Linux: calendarIcs tests count the work expandRule does instead of timing it | no | unreviewed |
| PR #2749 (12eb9fa8a) | ? | Page Frame: a thin frame's page corner nests inside the window's corner | no | unreviewed |
| PR #2751 (1879347af) | ? | Linux: windows show Ardia's logo, not Helium's | no | unreviewed |
| PR #2752 (bf6d6c9cd) | ? | Linux: Shift + mouse wheel over the sidebar switches profiles | no | unreviewed |
| PR #2754 (f162ae09d) | ? | Linux: Import finds Zen and Firefox where their current versions keep them | no | unreviewed |
| PR #2764 (c7c801663) | ? | Opt in to 0.2.47-nightly.6's press bounce, neutral folders and service icons from config.json | no | unreviewed |
| PR #2770 (2c2bb44ac) | ? | Tab switcher: follows light mode with a light panel and dark text | no | unreviewed |
| PR #2774 (2125128dc) | ? | Tabs: closing a pinned tab shows the next open pinned tab before the Tabs section | no | unreviewed |
| PR #2777 (094dab7c5) | ? | Symbols: centre the glyph on a pixel, so the Downloads arrow sits in the middle of its button | no | unreviewed |
| PR #2793 (1628f4ec2) | ? | Picture in Picture: the pointer shows the resize arrows wherever a press resizes the window | no | unreviewed |
| PR #2795 (917068cff) | ? | Android scanner: a pairing code the single QR reader misses gets a second look with the multi-code reader | no | unreviewed |
| PR #2803 (7672392e8) | ? | Sync: very large visit lists, folders, chains and backlogs no longer overflow or crawl | no | unreviewed |
| PR #2811 (b9f964127) | ? | Control socket: full control of the profile, self-describing methods | no | unreviewed |
| PR #2815 (785d069e3) | ? | Control socket: tile folders, page icons, live folders, setup codes, Air Traffic rules, and a read-only shared-folder list | no | unreviewed |
| PR #2816 (6e77413a1) | ? | Control socket: sync writes, extension install and settings, engine and URL settings, library events, window geometry | no | unreviewed |
| PR #2819 (038eb48f4) | ? | Tabs: letter tiles sit on their center | no | unreviewed |
| PR #2824 (6052665e7) | ? | Phones: Paste and Go on iPhone, and Voice Search and Incognito Tab tiles on Android | no | unreviewed |
| PR #2825 (3d8426e24) | ? | Tab strip: a refused strip command no longer blocks that strip, and is counted | no | unreviewed |
| PR #2833 (ea0e561a3) | ? | Hidden sidebar: the pointer crosses a shared screen edge freely, and coming straight back peeks | no | unreviewed |
| PR #2834 (310b88e84) | ? | Little Ardia: the switch for keeping new-tab links inside it is back, on by default | no | unreviewed |
| PR #2839 (61a3e48db) | ? | Mac: a press that brings Ardia forward reaches AppKit, so hover and the caret don't die (halfActive) | no | unreviewed |
| PR #2841 (b2a689d0b) | ? | Plugins: a password-manager contribution, and Apple Passwords on both engines | no | unreviewed |
| PR #2842 (7aab1829a) | ? | iPhone Duo: the page fills the screen again, with + and Tabs in the sensor strip | no | unreviewed |
| PR #2844 (98699ed23) | ? | Restore the tucked PiP player when its arrow is clicked | no | unreviewed |
| PR #2846 (ed5d28b02) | ? | Linux DevTools: switching back to a tab no longer leaves docked DevTools blank | no | unreviewed |
| PR #2855 (156f85726) | ? | Fix Manage Extension after a Settings search | no | unreviewed |
| PR #2857 (c12260244) | ? | Plugin sandbox: helpers can't launch apps outside it or reach other processes, sockets or services they don't need | no | unreviewed |
| PR #2864 (c7efa7ddb) | ? | Openers: switching tabs in one profile no longer clears another profile's opener links | no | unreviewed |
| PR #2865 (5c5be0898) | ? | Windows tour: a failed required stop is recorded, not fatal, and -Required keeps its value | no | unreviewed |
| PR #2869 (4fa66e385) | ? | Linux import: a cookie that matches a field name no longer withholds the whole import | no | unreviewed |
| PR #2870 (a40f0d3fe) | ? | Linux import: big and old histories are saved, and the summary counts only what was | no | unreviewed |
| PR #2871 (dc66e3257) | ? | Linux Downloads panel: clicks inside it work again | no | unreviewed |
| PR #2877 (bbc0838ee) | ? | Text: no optical lift for text without lowercase, and tab titles sit where Dia's do | no | unreviewed |
| PR #2891 (d325e35b8) | ? | iPhone: the page no longer shakes sideways in landscape | no | unreviewed |
| PR #2901 (8af161ce9) | ? | Android phone app: a Material You switch in Settings | no | unreviewed |
| PR #2932 (b7687c252) | ? | Linux: Turn On asks where the Sync folder goes, and Settings can move it while Sync is on | no | unreviewed |
| PR #2941 (53df2dd82) | ? | feat(webkit): WebKit pages at parity with Chromium for passwords, notifications, blocking, certificates and page tools | no | unreviewed |
| PR #2942 (141790aba) | ? | feat(engines): carry a site's sign-in between Chromium and WebKit | no | unreviewed |
| PR #2944 (f1f07177c) | ? | History: a page's title stays findable in the command bar after Sync brings in another Mac's visits | no | unreviewed |
| PR #2954 (5c887aeb5) | ? | Tab strip: favicon tabs keep their titles when there's room, and a group keeps a tab | no | unreviewed |
| PR #2970 (85da62788) | ? | React Native macOS: frames follow the window's own screen at its rate (100 Hz on a 100 Hz external display) | no | skipped-needs-probe (from results/patches_rows.md) |
| PR #2991 (a8d4700bc) | ? | Sidebar: tab titles keep their descenders at Large and Larger text | no | unreviewed |
| PR #3001 (77789bce3) | ? | Perf bench: the seed's other tabs load from [::1], so launch favicon counts stop racing | no | unreviewed |
| PR #3004 (a66a0c9e0) | ? | Sidebar: a live folder's icon and title line up with a normal folder's | no | unreviewed |
| PR #3012 (3e0e2d380) | ? | Peek: trackpad and mouse wheel scroll the Peek's page again | no | unreviewed |
| PR #3015 (38c3b9115) | ? | Command bar: typing no longer pays a rename lookup per candidate when no tab is renamed | no | unreviewed |
| PR #3022 (25abf14ef) | ? | Perf bench: every native-bench run starts from a warm uBlock Origin cache | no | unreviewed |
| PR #3025 (23d1c645e) | ? | Sidebar: folder outlines stay visible on any profile color | no | unreviewed |
| PR #3026 (4bfee877c) | ? | Text: selected tab titles stay put; command bar, footer and Settings labels centre their capitals | no | unreviewed |
| PR #3029 (6cc7ce190) | ? | CI: split the slow paths across runners and keep build caches | no | unreviewed |
| PR #3032 (0bc8cf7fe) | ? | Sidebar: the profile switcher clears the footer's Downloads button | no | unreviewed |
| PR #3035 (ac2ba9423) | ? | Sidebar: a scroll arms its hover-settle timer only when a row's hover is held | no | unreviewed |
| PR #3069 (e55b04545) | ? | Windows: the card re-measures at both of macOS's full-screen exit reports again | no | unreviewed |
| PR #3072 (e66c788a9) | ? | Perf bench: only a proven own browser is stopped, and a template needs installed components and both uBO stores | no | unreviewed |
| PR #3076 (45a58ea18) | ? | Content blocker: forgetting an unloaded profile no longer crashes the app | no | unreviewed |
| PR #3081 (5d58e98db) | ? | Tab rows watch the pages store for a screen share only while one names their tab | no | unreviewed |
| PR #3084 (2422a3ef9) | ? | Toolbar, sidebar and history hooks hear only the fields they show | no | unreviewed |
| PR #3098 (6cb8f4eef) | ? | A favicon update wakes only the Favicons showing that page | no | unreviewed |
| PR #3115 (86d45924f) | ? | Content blocker: the first call after a profile unloads loads it again instead of failing | no | unreviewed |
| PR #3117 (60222b555) | ? | Settings: choices turned off in 0.2.46 stay off after the update | no | unreviewed |
| PR #3118 (89c839bac) | ? | iPhone: SF Symbols, smooth rounded shapes, and Arc-style menu, search, switcher, start page and archive | no | unreviewed |
| PR #3133 (94529a1e6) | ? | Toolbar: back and forward answer on the press without sliding, and mount their handoff layers only while it runs | no | unreviewed |
| PR #3134 (4a13d4ed6) | ? | Windows: the app-drawn window buttons mount nothing where the system draws them | no | unreviewed |
| PR #3135 (91d16ceb2) | ? | Sidebar: the page's scroll edges sit in the views it already has | no | unreviewed |
| PR #3136 (ad8a29727) | ? | Mission Control: clicking an Ardia window brings it forward at once instead of after the link hold | no | unreviewed |
| PR #3138 (a0ddcfcf8) | ? | Linux host tests: the intro-music fade and the browser command route step a test clock instead of sleeping | no | unreviewed |
| PR #3143 (5a4aa0a15) | ? | Text inputs and the address bar centre their capitals | no | unreviewed |
| PR #3151 (6133fbb3b) | ? | Sleep Tab: tabs Chrome keeps only from automatic sleep sleep when you ask | no | unreviewed |
| PR #3164 (d83f625cc) | ? | Telemetry: nothing is counted while sharing is off, and nothing counted then is ever recorded or sent | no | unreviewed |
| PR #3194 (97ea6a673) | ? | Sidebar media controls: the pinned player and the pointer follow the setting | no | unreviewed |
| PR #3200 (f7a808517) | ? | App icon: the Dock keeps the picked icon after a download | no | unreviewed |
| PR #3217 (bebfc591e) | ? | Plugins v2 (1/3): @ardia/plugin-sdk, JSC Extension Host, and themed WebView primitives | no | unreviewed |
| PR #3218 (3d674c9a8) | ? | Plugins v2 (2/3): Manifest v2, lazy activation, granular permissions, and unified host API | no | unreviewed |
| PR #3229 (677a6e2b5) | ? | Engine badge: the compass sits in the middle of its plate | no | unreviewed |
| PR #3231 (27211dd43) | ? | Events: tab.idle fires once per idle stretch when other clients come and go | no | unreviewed |
| PR #3233 (baa0f23ba) | ? | Little Ardia: links a page opens with a scripted click stay in the little window | no | unreviewed |
| PR #3250 (8ba99988e) | ? | Store simulator: seeded random action sequences against the real browser store, with correctness rules and shrinking | no | unreviewed |
| PR #3251 (c9835bc38) | ? | Store simulator: cost and leak rules, listener calls per action, and the store's dependency map | no | unreviewed |
| PR #3258 (a067e3ba4) | ? | Tabs on top: a group opens and closes in one move, decided once | no | unreviewed |
| PR #3266 (0b1321f4b) | ? | Demo icons: control, option, shift and hand.raised.slash get web icons | no | unreviewed |
| PR #3269 (d983ef2ec) | ? | Release smoke: the passkey dialog check finds the iCloud Keychain sheet | no | unreviewed |
| PR #3274 (23de1afbb) | ? | Perf: plugin chrome and the password migration cost nothing without plugin UI | no | unreviewed |
| PR #3275 (ed5b2c7be) | ? | Tabs on top: nothing in a group draws over its neighbours mid-glide | no | unreviewed |
| PR #3280 (fed914e65) | ? | A pins-backup.json the store can't read is no longer replaced | no | unreviewed |
| PR #3284 (a300de6e9) | ? | Command bar: opens at its full size on the first frame, no grow (#3283) | no | unreviewed |
| PR #3286 (22a996d5c) | ? | Pins: closing a window that hands over two profiles keeps each one's Top Apps folder and page restore | no | unreviewed |
| PR #3288 (248e6b1d3) | ? | Picture in Picture: pinch and edge resizes follow every display frame | no | unreviewed |
| PR #3289 (36b2a17ec) | ? | Settings: closing the window clears its search, so opening it again starts fresh | no | unreviewed |
| PR #3294 (85f6a3b24) | ? | Bookmarks: the legacy bookmarks.json migration waits for Chrome's bookmark model | no | unreviewed |
| PR #3296 (bd3c62d48) | ? | Linux: the page no longer flashes when the hidden toolbar opens or folds away | no | unreviewed |
| PR #3303 (1efe8e7c7) | ? | Settings: pick what ⌃Tab does, the address bar, ⌘L and toolbar-on-scroll with picture cards | no | unreviewed |
| PR #3305 (d21575fab) | ? | Profile switcher: shown or hidden; each profile is a dot unless it has an icon | no | unreviewed |
| PR #3307 (e61ba6257) | ? | Theme: every preset colour can be edited; the separate custom swatch is gone | no | unreviewed |
| PR #3311 (89abb84e4) | ? | Release smoke: the windows helper skips non-finite frames; the passkey choice read skips on a locked screen | no | unreviewed |
| PR #3320 (f38cef3b0) | ? | Plugin toolbar badges round long counts instead of cutting them | no | unreviewed |
| PR #3334 (0444ebd87) | ? | Perf runs read a calendar fixture; the menu skips re-syncs for changes it can't show | no | unreviewed |
| PR #3342 (34d988c85) | ? | Picture in Picture: corner drags resize smoothly instead of jumping | no | unreviewed |
| PR #3345 (a65fc2c9a) | ? | Picture in Picture: a press or a two-finger move makes Ardia active so a pinch reaches the window | no | unreviewed |
| PR #3348 (56ecc00e1) | ? | Picture in Picture: Back to Tab from another app brings Ardia forward | no | unreviewed |
| PR #3367 (29fbe6c97) | ? | Passwords: the Apple Passwords plugin goes; 0.2.47 users move back to Ardia safely | no | unreviewed |
| PR #3368 (f45cdd89f) | ? | iCloud Passwords reaches Apple's helper in an entitled build; Secure Input released on window blur | no | unreviewed |
| PR #3372 (a9ae9111b) | ? | Linux: self-update asks for the password over a remote desktop | no | unreviewed |
| PR #3375 (09f772301) | ? | Linux: `ardia <command>` reaches the command when ~/.local/bin comes after /usr/bin | no | unreviewed |
| PR #3379 (4f6cfe39b) | ? | Content blocker: X.com search suggestions and @-mentions stop getting stuck loading | no | unreviewed |
| PR #3387 (0ef1fdceb) | ? | Picture in Picture: a window parked past the screen edge resizes where it is | no | unreviewed |
| PR #3389 (6ddfd13fa) | ? | Floating sidebar: its inset, height and corners follow the page frame | no | unreviewed |
| PR #3399 (ae5965979) | ? | Pin the Command Line plugin at 0.6.0 (agent fixes, signed) | no | unreviewed |
| PR #3401 (8e78c77a3) | ? | Scroll bars: bring back the thin page scroll bar choice that 0.2.46 users lost | no | unreviewed |
| PR #3404 (9de9e365f) | ? | Android: the bottom bar no longer opens and closes on its own at the bottom of a page | no | unreviewed |
| PR #3410 (06f887f0a) | ? | Linux engine: the UI can read the desktop's window-button layout and each window's maximized, tiled and full-screen state | no | unreviewed |
| PR #3413 (4561a2f7f) | ? | Android: switching tabs with the bar swipe lands at once, never flashes the wrong tab, and is shown once (#3411) | no | unreviewed |
| PR #3414 (11b9b284a) | ? | Android: with the Material You bar, a toast sits above the bottom bar and can be read (#3339) | no | unreviewed |
| PR #3419 (0db1efbbf) | ? | Android: keep Material 3 Pinch to Summarize card above the bottom URL bar | no | unreviewed |
| PR #3421 (b63ce283e) | ? | iPhone tabs: the switcher card is an instant copy of the screen, never a blank one | no | unreviewed |
| PR #3424 (3a239ed11) | ? | WebKit pages: file panels stay hidden in background mode, and a hidden page can't pile up dialogs | no | unreviewed |
| PR #3426 (7f58741c1) | ? | Android phone app: Material 3 Expressive dropdowns and AlertDialogs in Material mode | no | unreviewed |
| PR #3430 (05d38bad1) | ? | Linux: window buttons follow the desktop's button layout | no | unreviewed |
| PR #3433 (1f6b2d3a7) | ? | Linux: no window buttons on tiling desktops, and the restore glyph follows the real window state | no | unreviewed |
| PR #3437 (3f437daf7) | ? | Linux: a custom theme's Intensity, blur and grain show in the window | no | unreviewed |
| PR #3440 (ba9196a76) | ? | Picture in Picture: flicks always land, the tuck is easier to leave, releases settle on a spring, and a pinch keeps the video's shape | no | unreviewed |
| PR #3443 (234af5e31) | ? | Groups: Remove from Group keeps the selected tabs in their sidebar order | no | unreviewed |
| PR #3446 (d3fac160c) | ? | Linux: the window draws again, with no load-order cycle through @ardia/core | no | unreviewed |
| PR #3450 (5b0d218b3) | ? | Command bar: an impossible IP address like 192.168.0.256 searches instead of opening | no | unreviewed |
| PR #3454 (765d68469) | ? | Tabs: closing the tab in front no longer wakes the tab you just put to sleep | no | unreviewed |
| PR #3464 (e1a942556) | ? | Tab switching: ⌃Tab follows Chrome's MRU switch, and switcher cards never flash white | no | unreviewed |
| PR #3470 (e0351f2a9) | ? | Linux: windows follow the native window shape, and Ardia's interface is clipped to it | no | unreviewed |
| PR #3479 (90a6b6e5d) | ? | Linux: page corners follow their pane, so no colour shows behind them | no | unreviewed |
| PR #3488 (05364477b) | ? | Linux CI: the tiling-desktop list check reads the shell's array, not the `]` in `string[]` | no | unreviewed |
| PR #3491 (b33552305) | ? | Little Ardia: a link from another app no longer blinks out the main window | no | unreviewed |
| PR #3497 (32909de64) | ? | Android: Incognito says to update the WebView instead of leaving blank, dead pages | no | unreviewed |
| PR #3498 (4c3e12527) | ? | Android: presses in the page menu, Settings and the deck bar work after they slide | no | unreviewed |
| PR #3500 (7feacb7d8) | ? | Content blocker: clean up saved filter lines Hide Element could not have written | no | unreviewed |
| PR #3502 (2a4c7278e) | ? | Search: rebuild custom search engines from their declared fields | no | unreviewed |
| PR #3504 (0c19f1ce0) | ? | Plugins: every tab and group operation uses the plugin URL rules | no | unreviewed |
| PR #3510 (1bd0e874e) | ? | Hover: the highlight follows a moving pointer while a list scrolls, and never lands on a part the list hides | no | skipped-needs-probe (from results/patches_rows.md) |
| PR #3515 (36f0fa0df) | ? | Settings: show content faster and avoid blank window on open | no | unreviewed |
| PR #3517 (48b84ee18) | ? | Hide Element: start and confirm picks only through the browser | no | unreviewed |
| PR #3523 (58f6a81f4) | ? | Settings: check a settings write before anything is derived from it | no | unreviewed |
| PR #3526 (a630c15f2) | ? | iPhone UI consistency: shared pieces, states, wording and accessibility across every screen | no | unreviewed |
| PR #3533 (865bddbe4) | ? | Tabs on top: closing the last tab widens its neighbour instead of shoving the row right | no | unreviewed |
| PR #3535 (f5172e085) | ? | Reader: keep the look only for the page the reader was opened on | no | unreviewed |
| PR #3548 (805657fc9) | ? | Session: one malformed pin choice in session.json no longer crashes every launch | no | unreviewed |
| PR #3553 (454ff6a79) | ? | Android: a page scrolled while still loading gets a new picture, so the first switch after a launch shows where it was left (#3496) | no | unreviewed |
| PR #3557 (7043e4579) | ? | Sync: All Open Tabs forgets the pages of tabs that are closed | no | unreviewed |
| PR #3563 (1c9d640e0) | ? | Reader: the reader page draws no text size or font controls | no | unreviewed |
| PR #3571 (7c641562c) | ? | Tests: boundary table and hostile inputs checked at every privileged sink | no | unreviewed |
| PR #3574 (f79da0978) | ? | Traffic lights: they keep following the sidebar after page full screen | no | unreviewed |
| PR #3595 (c0857bf62) | ? | Engine: Helium 0.22.2 (canvas noise fixes) on Chromium 158.0.8127.36 | no | unreviewed |
| PR #3601 (116e866fc) | ? | iPhone: the bottom bar's glass floats on the page with no band behind it, and a failed page is one surface | no | unreviewed |
| PR #3611 (de1aa2b0a) | ? | New tab pill: "New tab opened" centres its capitals | no | unreviewed |
| PR #3615 (84f6d1b0a) | ? | Fix Android Material You Settings, tabs, and search inconsistencies | no | unreviewed |
| PR #3636 (cf35eb80c) | ? | Sidebar peek: slide in without overshooting or pulling back | no | unreviewed |
| PR #3640 (fccf1eb67) | ? | Linux: clip overflowing page viewports to the card instead of resizing per frame | no | unreviewed |
| PR #3646 (653edcaf6) | ? | Mac: a hidden WebKit tab no longer blanks every tab opened before it | no | unreviewed |
| PR #3647 (5d45c7620) | ? | Sidebar: a scroll never pays for tearing down the hover card or rebuilding drag regions | no | unreviewed |
| PR #3651 (f57a7d732) | ? | main CI: engine-key ignores Python bytecode, one repo name, fresh meadow posters, test_cast reads copies.tsv | no | unreviewed |
| PR #3668 (207150ada) | ? | Security policy: how to report a vulnerability privately, what's supported and in scope | no | unreviewed |
| PR #3670 (d3b8f8ff9) | ? | Report a Problem: Windows reports send, and Try Again starts over when the files changed | no | unreviewed |
| PR #3673 (65234fa4b) | ? | Command bar: ⌘Z after the bar closed no longer crashes (0.2.47) | no | skipped-needs-probe (from results/patches_rows.md) |
| PR #3674 (fe5ba6cba) | ? | The ardia command fully controls the browser, and the engine stops deleting tabs under live CLI sessions | no | unreviewed |
| PR #3675 (277bf39f2) | ? | Launch telemetry: cold_nth and version_age, so a two-day-old version stops reading 50% slower (#3650) | no | unreviewed |
| PR #3687 (93fa7607e) | ? | Dashboard: Mac crash and freeze frames read as function names, not raw offsets | no | unreviewed |
| PR #3690 (4a179110c) | ? | Ratchet: the toolbar's tab swipe area and the ⌃Tab follow cost nothing on tab actions again (#3676) | no | unreviewed |
| PR #3693 (7e10e213d) | ? | Engine key: hash the Windows engine's own build plan, keeping the Mac and Linux keys and their history unchanged | no | unreviewed |
| PR #3694 (3fb3a2fc0) | ? | Sign-in carry: stop reading the whole cookie jar on the main thread; freezes blamed on session saves were the carry's | no | unreviewed |
| PR #3695 (764dedd64) | ? | Window drag: macOS moves the window again on 27.2+, so tiling, snapping and Spaces work | no | unreviewed |
| PR #3696 (46c92cf86) | ? | Tabs on top: every open tab stays in the strip, which scrolls instead of hiding tabs in the menu | no | unreviewed |
| PR #3698 (7224b921e) | ? | Command bar: an open tab that matches well comes before search suggestions, and ⌘T switches to it instead of opening a duplicate | no | unreviewed |
| PR #3699 (78dce03bc) | ? | Command bar: the inline completion no longer blinks off and on with every keystroke | no | unreviewed |
| PR #3709 (7ef24941b) | ? | Mac: hide WebKitTab itself when a WebKit tab is hidden | no | unreviewed |
| PR #3725 (a20a2ce3d) | ? | iPhone: touches answer at once, the chrome keeps up with the page, and glass stops flashing | no | unreviewed |
| PR #3729 (65d843621) | ? | Launch: tab badges and closed popups mount only once they show | no | unreviewed |
| PR #3730 (39597c21f) | ? | Tabs: a title edit or a switch finds the changed tabs from the edit, not by scanning every tab | no | unreviewed |
| PR #3733 (17c57c4a1) | ? | Sync: the Mac and iPhone apps use the Rust core for vault crypto and the recovery phrase | no | unreviewed |
| PR #3735 (69dcc6dbf) | ? | Agent worktrees: link node_modules into one read-only install per lockfile instead of cloning it | no | unreviewed |
| PR #3738 (1c7779173) | ? | Sidebar: hovering a tab row builds 5 components for its close button instead of 8 | no | unreviewed |
| PR #3739 (0766f8366) | ? | Command bar: a caret move while typing no longer makes a React commit | no | unreviewed |
| PR #3743 (90cca7aa5) | ? | build-app: reuse built apps and build incrementally across worktrees | no | unreviewed |
| PR #3746 (cac4684bb) | ? | Sidebar: a profile swipe does no off-screen work while the pages move | no | unreviewed |
| PR #3748 (eacae82d9) | ? | Sidebar: folders and tab groups open and close on Core Animation | no | unreviewed |
| PR #3749 (a31578ac5) | ? | CI: move long Checks, Linux and Android jobs to Boat when GitHub runners are busy | no | unreviewed |
| PR #3751 (b39b827b9) | ? | New Tab: Enter hides the New Tab page at once and removes it after the page loads (#3719) | no | unreviewed |
| PR #3753 (29eab9289) | ? | Tabs: projecting the store onto Chrome's strips costs the strip's tabs, not tabs × groups × members | no | unreviewed |
| PR #3755 (12f9fd575) | ? | Toolbar: the stop button breathes on Core Animation, so a loading tab stops waking the app every frame | no | unreviewed |
| PR #3759 (239fcaaef) | ? | Android: real Liquid Glass, a lens and rim light ported from liquid-dom, with native Glass as the default | no | unreviewed |
| PR #3760 (fa92aaf4e) | ? | Sync: a cycle with nothing new no longer walks each profile's whole history | no | unreviewed |
| PR #3765 (4e8b54a6f) | ? | Sync: every "where is Sync" hint points at Settings › General › Sync | no | unreviewed |
| PR #3769 (b27ff8234) | ? | plugin-broker: host tests build the sdk-bench bundle themselves, so confine_order passes on a fresh checkout | no | unreviewed |
| PR #3770 (7e35288be) | ? | Perf gate: same verdict, less waiting | no | unreviewed |
| PR #3772 (c64345805) | ? | Linux acceptance: wait 15 s for the DevTools socket and retry startup connects | no | unreviewed |
| PR #3774 (23f146437) | ? | Android tab view: the Archive card comes back after a switch to Incognito and back | no | unreviewed |
| PR #3776 (d3696144e) | ? | Linux CI: allow apt release info changes in linux-setup | no | unreviewed |
| PR #3780 (f6abe0218) | ? | Windows CI: real input beside the launch checks, pnpm install retries, and a working first-run tour stop 06 | no | unreviewed |
| PR #3798 (bb040d850) | ? | Release: a one-second preflight that fails before the build | no | unreviewed |
| PR #3800 (cd5125751) | ? | Mac app: stamp which engine it was built against and fail fast on a mismatched public interface | no | unreviewed |
| PR #3801 (b75e0f36b) | ? | Engine patches: every patch says why it exists and when it can go, checked by a test | no | unreviewed |
| PR #3803 (8c6ed2135) | ? | Android: a slightly moving tap on a drawn menu row opens it instead of leaving the menu open | no | unreviewed |
| PR #3807 (51d905ec5) | ? | Copied and shared links can't skip tracker stripping | no | unreviewed |
| PR #3810 (bae0bc974) | ? | CI: lock the regression tests of closed bugs, and check the tests the parity doc cites | no | unreviewed |
| PR #3811 (b3ab782f9) | ? | Privacy: audited list of every host Ardia contacts, test-enforced, and notification icons that never fetch from the web | no | unreviewed |
| PR #3816 (eba4e128d) | ? | Mac CI: save the engine cache on main so runs stop re-downloading it | no | unreviewed |
| PR #3817 (16bd29801) | ? | Engine series: a checkout-free CI check that every patch applies to the published series base with zero fuzz | no | unreviewed |
| PR #3819 (2b7ca9638) | ? | Conventions: no comments, no bare sleeps and dated skips, checked across the repo | no | unreviewed |
| PR #3820 (7311a2af6) | ? | Streamline context menus, the menu bar and Settings descriptions | no | unreviewed |
| PR #3821 (ebf5eaa04) | ? | Session: a damaged session.json is kept aside and restored from a daily backup, never written over | no | unreviewed |
| PR #3833 (992be52bd) | ? | Secrets stay branded in JS, and telemetry, logs, sync and the socket refuse them | no | skipped-needs-probe (from results/ts_logic_packages.md) |
| PR #3836 (fa4edba7f) | ? | Settings: settings.set and config.json take the per-profile switchProfile shortcuts settings lists | no | unreviewed |
| PR #3838 (4b1a3d091) | ? | Plugin sandbox denies by default; archive and import ZIP caps; plugin Swift tests on PRs | no | unreviewed |
| PR #3844 (b527b5132) | ? | Windows: background tab renderers in efficiency mode, with calls and picture in picture kept at full speed | no | unreviewed |
| PR #3851 (6ba598167) | ? | Warn about background tabs that keep the CPU busy | no | unreviewed |
| PR #3854 (5c47eef9d) | ? | Perf bench: memory rows show the Hermes heap and live objects beside the browser process | no | unreviewed |
| PR #3871 (6098614e8) | ? | Tabs: After closing a tab can pick the tab below (Tab to the right across the top) | no | unreviewed |
| PR #3875 (db7417574) | ? | Ratchet: run the sessions side by side, retry only what went over, trim the churn's dead sleeps | no | unreviewed |
| PR #3879 (4d9d8f2ab) | ? | Plugins: official plugin updates that ask for nothing new install without asking | no | unreviewed |
| PR #3884 (3441cea0c) | ? | Tabs: choose which tab comes forward after closing one (previously active, or the tab above) | no | unreviewed |
| PR #3886 (5115e8b5e) | ? | Favicons: a private window reads other profiles' icon stores read-only | no | unreviewed |
| PR #3908 (787bd473e) | ? | Control socket: control.devtoolsEndpoint hands the DevTools token only to programs the socket let in | no | unreviewed |
| PR #3909 (6e6dee6c9) | ? | Settings: picture choice for After closing a tab in Appearance › Switching tabs | no | unreviewed |
| PR #3934 (77edc33e1) | ? | Linux update notices can be dismissed without opening the release page | no | unreviewed |
| PR #3935 (69c660c45) | ? | Ungrouping a shared pinned folder keeps its tabs in every window | no | unreviewed |
| PR #3939 (279ed1c26) | ? | Live folders: the refresh spinner turns around its circle's centre | no | unreviewed |
| PR #3941 (f966e53b8) | ? | Android Glass: the collapsed host pill shows its site again | no | unreviewed |
| PR #3967 (14db917fd) | ? | Pinned tiles: double-click refreshes a tile already at its pinned URL (Dia parity) | no | unreviewed |
| PR #3968 (fbcea68f2) | ? | Rust core: ardia-update-core verifies signed Linux update manifests, with a C ABI and shared vectors | no | unreviewed |
| PR #3969 (307b1a5d1) | ? | Engine key: read platform sets in series selectors and GN conditions, keeping every published Mac and Linux key | no | unreviewed |
| PR #3972 (9bdf45951) | ? | Desktop UI: apps/linux becomes apps/desktop with --mode linux and --mode win | no | unreviewed |
| PR #3979 (85a4b4f80) | ? | Picture in Picture: pinch and ⌘-scroll reach an unfocused PiP window without a click | no | unreviewed |
| PR #3982 (d56852d9d) | ? | Rust core: Chromium bookmarks parser in ardia-import-core behind libardia_import | no | unreviewed |
| PR #3985 (6090f03b8) | ? | iPhone: Release builds start again instead of failing on drawnMenuActionChosen | no | unreviewed |
| PR #3994 (548b7471b) | ? | Control socket: devtools.* for performance insights, Issues, source-mapped stacks, the CSS cascade and logpoints | no | unreviewed |
| PR #4000 (41bb63cdd) | ? | Engine CLI: connection-tied holds, always-on console ring, page signals, live background tabs | no | unreviewed |
| PR #4002 (512779e92) | ? | Host API schema: module domains for positional Expo functions, piloted with shaders | no | unreviewed |
| PR #4003 (2a67aa1a9) | ? | Phones: the app icon draws edge to edge, with no outline | no | unreviewed |
| PR #4011 (7d32a099b) | ? | Rust core: Netscape HTML bookmarks parser in ardia-import-core behind libardia_import | no | unreviewed |
| PR #4013 (43e12866a) | ? | iPhone: a web video's Picture in Picture floats the video instead of Ardia's squashed UI | no | unreviewed |
| PR #4014 (be30513cc) | ? | Linux updater: verify update manifests with ardia-update-core | no | unreviewed |
| PR #4024 (0da652dae) | ? | Favicons: a tab switch no longer wakes every Favicon's private-window flag | no | unreviewed |
| PR #4025 (90ad0a62b) | ? | Command bar: suggestions do less work per key again, back under the ratchet ceilings | no | unreviewed |
| PR #4031 (5fef08155) | ? | Busy tab watch: no store listener on tab switches | no | unreviewed |
| PR #4035 (1e9adc44f) | ? | Host API schema: module domains for shell, sync and import | no | unreviewed |
| PR #4051 (842f6e33c) | ? | Linux: drop a closed tab's binding and viewports instead of keeping them until the window closes | no | unreviewed |
| PR #4052 (77f36e577) | ? | Windows: restartable RNW-to-WebUI data migration with rollback proof | no | unreviewed |
| PR #4054 (108c6c3e7) | ? | iPhone: our Liquid Glass instead of Apple's, live over the page on every surface | no | unreviewed |
| PR #4060 (65406d12d) | ? | Plugins v2: redacted state event subscriptions and validated state intents | no | unreviewed |
| PR #4062 (bdf59bd17) | ? | Control socket: spaces, tab groups, bookmark folders and silent file upload/download arms | no | unreviewed |
| PR #4063 (6548c5cd6) | ? | Engine CLI: control-socket DevTools sessions, native snapshot, settle barrier, pre-click hit test and offscreen screenshots | no | unreviewed |
| PR #4064 (5b26dcfe3) | ? | Split View: stacked splits, and moving panes by menu, keyboard and drag | no | unreviewed |
| PR #4065 (322eb6975) | ? | Verify Windows update manifests with Ed25519 via ardia-update-core | no | unreviewed |
| PR #4072 (58f5b0cc8) | ? | iPhone: owner-reported regressions: search margins, no bounce, menu icons, bar fold, round buttons, instant Settings titles | no | unreviewed |
| PR #4074 (225c90f21) | ? | Use continuous corner curves across browser chrome | no | unreviewed |
| PR #4075 (3b059f9bb) | ? | Align sidebar URL controls to the field inset | no | unreviewed |
| PR #4086 (cbaef84d1) | ? | Android: Material Symbols in both designs, with icons that mean the right thing | no | unreviewed |
| PR #4088 (b433191ec) | ? | Windows WebUI host: desktop documents, generated routes, startup migration, asset containment, and HTMAXBUTTON state | no | unreviewed |
| PR #4090 (53fe15e2a) | ? | ⌘+Scroll Zoom on/off: users can turn off ⌘-scroll page zoom from Settings again | no | unreviewed |
| PR #4103 (f47cee370) | ? | Hidden sidebar: the edge peeks while the screen is shared in Slack | no | unreviewed |
| PR #4108 (60d0a30cd) | ? | Toolbar Navigation Set: reload now matches the line weight of back and forward | no | unreviewed |
| PR #4117 (2a3251058) | ? | Picture in Picture: a PiP opened by an app switch no longer closes on the first press, and a gesture log in Copy Diagnostics | no | unreviewed |
| PR #4119 (a171c8a32) | ? | Keep New Tab command bar open and restore focus when overlays take key window (macOS) | no | unreviewed |
| PR #4131 (8aea687a4) | ? | Site: Sponsors under Contributors, with monthly donors listed automatically | no | unreviewed |
| PR #4138 (664bb0029) | ? | WebKit: keep video in full screen when the player enters full screen | no | unreviewed |
| PR #4148 (532596b46) | ? | Windows: delete React Native Windows and its legacy shims | no | unreviewed |
| PR #4150 (0c1d0a303) | ? | Picture in Picture closed while away stays closed until you're back | no | unreviewed |
| PR #4151 (46140feef) | ? | Windows WebUI: signed in-app updater (windows-update.json + ardia-update-verify) | no | unreviewed |
| PR #4157 (8784fb838) | ? | Onboarding: the question column scrolls natively, and Cancel and the pill labels are centred | no | unreviewed |
| PR #4162 (a6d624138) | ? | Windows engine: default flagless launch to WebUI when ArdiaApp.dll is absent | no | unreviewed |
| PR #4163 (52d6e7e89) | ? | Pinned tabs: the hover card shows a media player only once the tab's media has played | no | unreviewed |
| PR #4169 (e6f423e69) | ? | Mac: closing a tab with a sign-in dialog open no longer crashes | no | unreviewed |
| PR #4170 (100c63fab) | ? | Plugins: official copies move into place before they're sealed; symlinked ~/.local/bin works | no | unreviewed |
| PR #4176 (f56d2642b) | ? | Session: an older build never writes over a session.json from a newer build | no | unreviewed |
| PR #4177 (13ab99091) | ? | Command bar: a second ⌘L closes it and returns the keyboard to the page | no | unreviewed |
| PR #4178 (002d487df) | ? | Engines: a tab a page opened onto a streaming site moves to WebKit (#2158) | no | unreviewed |
| PR #4180 (b91d4c1d3) | ? | Settings: Manage Extensions opens Profiles at the Extensions section | no | unreviewed |
| PR #4181 (0057e7724) | ? | Settings › Profiles: the profile picker is the first thing on the page | no | unreviewed |
| PR #4187 (015beb4d6) | ? | Linux: start new installs in sidebar tabs | no | unreviewed |
| PR #4188 (0510ab4b2) | ? | Split View: Esc on a new empty pane closes it | no | skipped-needs-probe (from results/patches_rows.md) |
| PR #4189 (611122cf4) | ? | Main-thread freezes from 0.2.48: engine reply scans, file opens, WebKit cookie scans, intro music; name system freeze frames | no | unreviewed |
| PR #4190 (929ff8403) | ? | Peek: the card's top-bar buttons take a press while the card is pinched | no | skipped-needs-probe (from results/patches_rows.md) |
| PR #4191 (1522856c9) | ? | Pages keep hover and clicks under faded-out views; hover loss lasting until quit is reported | no | skipped-needs-probe (from results/patches_rows.md) |
| PR #4192 (c9e6e183c) | ? | Light mode: a readable caret and inline completion in every field, and stronger quiet bar glyphs | no | skipped-needs-probe (from results/patches_rows.md) |
| PR #4194 (691fc334b) | ? | Clear: a second click closes the tab it kept, as in Arc | no | unreviewed |
| PR #4195 (2ea13b577) | ? | Peek: ⌘W closes the Peek even while its Find bar is open | no | unreviewed |
| PR #4196 (9ed6e359d) | ? | Downloads button: its own right-click menu with Clear Downloads | no | unreviewed |
| PR #4197 (cf00130b6) | ? | Minimalism mode: letters stay the default; site logos and custom letters are choices | no | unreviewed |
| PR #4198 (e8adc8399) | ? | Live folders: the warning sign sits at the header's far right | no | unreviewed |
| PR #4199 (41001ab8d) | ? | Hidden sidebar: a hairline edge around the floating sidebar | no | unreviewed |
| PR #4200 (7f6728070) | ? | Linux and Windows: the tab group Color menu draws the Mac's swatches | no | unreviewed |
| PR #4203 (2c19cea1b) | ? | Telemetry: close the non-Windows gaps from the problem report | no | unreviewed |
| PR #4204 (dc31f6b60) | ? | Tabs: always-on console and network diagnostics, and trusted input without a debugger | no | unreviewed |
| PR #4207 (4a9e2d718) | ? | Plugin pages sit on the same backdrop as the new tab page | no | unreviewed |
| PR #4208 (f745845e3) | ? | Windows WebUI: Ardia.Browser AppUserModelID and a working maximize button | no | unreviewed |
| PR #4214 (5680f3246) | ? | Match the address-bar loading glow to the profile and field | no | unreviewed |
| PR #4215 (b6d36dbf8) | ? | Linux: launch no longer sends the Mac-only WebKit fraud-warnings call | no | unreviewed |
| PR #4216 (e81bb76d2) | ? | ardia command: the engine stopping control itself is not the user's Off | no | unreviewed |
| PR #4218 (fa2892876) | ? | Top strip: the selected tab's close button covers its title | no | unreviewed |
| PR #4220 (941039297) | ? | Profile swipe: the profile beyond is prepared at rest, and settles report their late frames | no | unreviewed |
| PR #4224 (db4bbc70f) | ? | Picture in Picture: a video PiP opens in its video's shape after one left on another display | no | unreviewed |
| PR #4227 (89a3e26af) | ? | Picture in Picture: a video PiP reopens at its remembered size in its video's shape | no | unreviewed |
| PR #4231 (96e1861c7) | ? | Onboarding: eliminate web/desktop compositor flicker and scroll snap-back judder | no | unreviewed |
| PR #4238 (55f041374) | ? | Linux: a password typed through an input method leaves no copies in Chromium's IME layer | no | unreviewed |
| PR #4239 (95d939c8c) | ? | Linux: an .rpm and a Flatpak on every release | no | unreviewed |
| PR #4241 (1513625c0) | ? | Linux: Little Ardia, Settings and Import float over the main window on tiling compositors | no | unreviewed |
| PR #4254 (ceae550b7) | ? | Phone: + opens search with the space's pinned sites above the field | no | unreviewed |
| PR #4255 (7b65e98f8) | ? | iPhone: no shadows left around the collapsed bar, and one Liquid Glass look | no | unreviewed |
| PR #4259 (724e4589f) | ? | WebKit pages: a page in full screen fills the screen instead of sitting at its windowed size in the corner | no | unreviewed |
| PR #4268 (043a4cc89) | ? | Little Ardia: a link from another app holds the main window back while the Dock is shown | no | unreviewed |
| PR #4286 (b423fb9fe) | ? | WebUI: a New Tab never lingers over the incoming page on a tab or profile switch | no | unreviewed |
| PR #4289 (58e41b396) | ? | Desktop engine: shared gesture router and spring pager engine | no | unreviewed |
| PR #4290 (617f872f2) | ? | Desktop engine: shared optimistic tab switch and reveal coordinator | no | unreviewed |
| PR #4293 (99f250ca9) | ? | Desktop engine: shared compositor-locked layout drag and Viz surface sync coordinator | no | unreviewed |
| PR #4294 (359e6409e) | ? | Signal-0 liveness checks count EPERM as alive, so a sandbox doesn't read live processes as gone | no | unreviewed |
| PR #4295 (88443ff6b) | ? | WebKit pages: a ranged site-data clear keeps older permissions, external-app allowances and HSTS | no | unreviewed |
| PR #4296 (0eaeff3e8) | ? | Desktop WebUI: share one renderer process across regular chrome://ardia/ shell windows | no | unreviewed |
| PR #4297 (8f0030e34) | ? | Sync: journal what a cycle is about to apply, and apply it again after a crash before Chrome saved it | no | unreviewed |
| PR #4300 (0fd2cd901) | ? | Imports: a repeat import adds only the bookmarks the profile lacks, and Arc profiles keep their pins | no | unreviewed |
| PR #4301 (016bc3a04) | ? | Session: lossless round-trip between React Native macOS list format and desktop WebUI table format | no | unreviewed |
| PR #4302 (5fcdfa966) | ? | WebUI: compositor profile pager with ScrollTimeline tint and spring settle parity | no | unreviewed |
| PR #4303 (c7ae871c4) | ? | WebUI: compositor PeekStage motion and shared PopoverBubble host contract | no | unreviewed |
| PR #4304 (d0747cd50) | ? | Peek: draw the page at 100%, and ask the page's beforeunload before closing | no | unreviewed |
| PR #4305 (9327159c1) | ? | Auto PiP: Google Meet pops out when you leave its window or Space, not only its tab | no | unreviewed |
| PR #4307 (1ea49378f) | ? | macOS: dev-only WebUI shell flag (ARDIA_SHELL=webui) and apps/desktop --mode mac target | no | unreviewed |
| PR #4308 (70a54b0d5) | ? | Bench: interleaved macOS React Native vs WebUI shootout and parity gate | no | unreviewed |
| PR #4310 (020da49aa) | ? | Sidebar: fallback favicon initials sit on their tile's centre | no | unreviewed |
| PR #4311 (209c721f5) | ? | Tab switcher: ⌃Tab picks an order and a look, with a compact list, and Chrome's MRU switch is gone | no | unreviewed |
| PR #4312 (35b2b6a84) | ? | 0.2.48 Mac freezes and launch diagnosis: async window compositor teardown, indexed history apply, launch page-in counts | no | unreviewed |
| PR #4313 (43bdf5439) | ? | Settings: ⌘Z undoes typing in the search field, and "sidebar" finds Auto-Hide Tabs | no | unreviewed |
| PR #4314 (4becab774) | ? | Command bar, split pane and paste: a key press repairs a half-active Ardia, split panes suggest like the command bar, ⌘V pastes rich text and file URLs | no | unreviewed |
| PR #4316 (a964650a4) | ? | macOS WebUI dev engine: Liquid Glass (NSGlassEffectView), native menus, and non-activating NSPanel popovers | no | unreviewed |
| PR #4317 (eaa90573a) | ? | Mac crashes: name how the process ended, fix the RendererStartupHelper CHECK, gate releases on engine symbols | no | unreviewed |
| PR #4320 (55848a528) | ? | Translate pages 2–3× faster by packing short text, fix pages that failed to translate, and add Translate to the page's right-click menu | no | unreviewed |
| PR #4327 (35cead28e) | ? | Fix demo theme rendering and web/Windows WebGL shader and reduced-motion bugs | no | unreviewed |
| PR #4335 (f7cba8dec) | ? | iPhone: Spaces sheet's Archive is a circle, Done and the page dots are capsules | no | unreviewed |
| PR #4348 (533e4a206) | ? | Mac WebUI: native dialogs, quit and window-close lifecycle, real window state (Wave B) | no | unreviewed |
| PR #4355 (0c11c722e) | ? | Mac WebUI: Settings and new windows, ⌘ shortcuts, native traffic lights, glass under the shell, merged sessions (#4336) | no | unreviewed |
| PR #4357 (ed76c14a2) | ? | Mac WebUI Wave D: full native menu bar, Liquid Glass NSPanel popovers and glass surfaces (#4339) | no | unreviewed |
| PR #4361 (4a4b7627e) | ? | Phone: hold a past search to delete it, after a Cancel/Delete confirm | no | unreviewed |
| PR #4367 (fad6f3af2) | ? | Mac WebUI: native trackpad phases for profile swipes and page back/forward | no | unreviewed |
| PR #4369 (deba4c14c) | ? | Omnibox: fix fast-typing main-thread freezes and search suggestion 429 storms | no | skipped-needs-probe (from results/patches_rows.md) |
| PR #4376 (0cfc0eea6) | ? | Picture in Picture: a video PiP stays where it is while a file picker is open | no | unreviewed |
| PR #4377 (b0512d31a) | ? | Web Liquid Glass: Tahoe-style directional rim, no white slab, no stale backdrop after a swipe | no | unreviewed |
| PR #4380 (dcfda60bb) | ? | Mac WebUI: Settings closes, Finder launch, native Liquid Glass with native backdrop, Live documents, grain and swipe polish | no | unreviewed |
| PR #4382 (eb1aa1901) | ? | Mac WebUI: default-initialize the dialog Response text so main's Checks pass on clang | no | unreviewed |
| PR #4383 (262ae2749) | ? | iPhone: submit a stable build to the App Store from iOS Release | no | unreviewed |
| PR #4385 (40b352fb0) | ? | iPhone: Pinch to Summarize follows the fingers, folds the page and writes the summary in line by line | no | unreviewed |
| PR #4398 (be966e0a3) | ? | Match tab menu button corners to the tab radius | no | unreviewed |
| PR #4399 (6588cdd84) | ? | Remove the cleaned count from New Tab | no | unreviewed |
| PR #4401 (aa0504a0d) | ? | Center the close icon in its tab button | no | unreviewed |
| PR #4405 (3ff7b3ec7) | ? | Thicken macOS Back, Forward, and Reload icons | no | unreviewed |
| PR #4408 (a1780e32d) | ? | Close Duplicate Tabs: close the extra copies of a page, with Undo | no | unreviewed |
| PR #4409 (eb0ff4c50) | ? | Sort Tabs by Site or by Title, with Undo | no | unreviewed |
| PR #4411 (d5172ea0f) | ? | Unpinning a shared folder keeps its tabs in every window | no | unreviewed |
| PR #4415 (c2361b1b0) | ? | Profiles: the + in Settings › Profiles opens Create a Profile again | no | unreviewed |
| PR #4425 (ed8d6fa64) | ? | Add close button and Settings toggle for the automation control pill | no | unreviewed |
| PR #4433 (9fbcf7197) | ? | Claude Site Search: pressing Tab after claude.ai now opens your prompt directly on Claude | no | unreviewed |
| PR #4436 (15c0128dd) | ? | Sync Folder Recovery: users see why their sync folder is unavailable and can recreate it in one click | no | unreviewed |
| PR #4450 (72b8425f4) | ? | Android: inner-scroller pages scroll back up and fold the bottom bar | no | unreviewed |
| PR #4451 (828e0e5f4) | ? | Sync keeps its setup and waits when its data disappears from the sync folder | no | unreviewed |
| PR #4473 (8b507ef6c) | ? | Onboarding: the Command Line consent sheet shows when its download finishes, instead of sitting on "Installing…" | no | unreviewed |
| PR #4479 (5c6aa4c25) | ? | Linux: a tab closed by tab.close is released and left without error | no | unreviewed |
| PR #4484 (e3c3bb8cb) | ? | iPhone: Pinch to Summarize draws the tab's own space, not the last look remembered | no | unreviewed |
| PR #4504 (a2f5c71a1) | ? | WebKit pages in full screen: a tab switch no longer blanks the page, and a moved tab keeps it | no | unreviewed |
| PR #4505 (21dd66ef5) | ? | iPhone: the saved launch look follows the current space, not the last background drawn | no | unreviewed |
| PR #4506 (e98df628a) | ? | Phone: web pages keep your Light, Dark or System choice, not the colour theme's, and their loading card matches | no | unreviewed |
| PR #4510 (957cee0d8) | ? | Phone: a page whose engine process ended reloads cleanly when it's shown again | no | unreviewed |
| PR #4511 (cb27801e3) | ? | Settings: opening Shortcuts reuses the menu list the window already read | no | unreviewed |
| PR #4514 (f411fecc9) | ? | iPhone: Settings panes slide in whole, theme picking works like the Mac, only long lists bounce | no | unreviewed |
| PR #4516 (6d1b30697) | ? | History, sidebar stalls and extension toolbars: stop the work that piles up while batches keep coming | no | unreviewed |
| PR #4517 (3c8b3967d) | ? | Engine crashes: a failed check names its source line and where its task was posted | no | unreviewed |
| PR #4518 (311a28c83) | ? | WebKit tabs: mouse Back and Forward buttons navigate instead of clicking the page | no | unreviewed |
| PR #4519 (4a7d5884f) | ? | Command bar: one ↓ moves past held rows; New Tab follows an extension's page | no | covered (from results/packages_engine_rest.md) |
| PR #4520 (f3919fc83) | ? | Sidebar, tiling menu, Playing now card and pinned tabs: four fixes from the 4b batch | no | unreviewed |
| PR #4521 (c6872fd9a) | ? | Peek and autoplay: Gmail-style links peek from pinned tabs; embedded players ignore the parent's navigating click | no | unreviewed |
| PR #4524 (87df0a52c) | ? | Extensions survive a move to a new Mac; a missing report uploader is no longer "offline" | no | unreviewed |
| PR #4525 (aec85f37b) | ? | Memory Saver: pinned and unused tabs sleep on a timer, sleeping tabs start waking on hover, and the budget stops at a ceiling | no | unreviewed |
| PR #4527 (a24962308) | ? | Sync: a second Mac waits for its downloads, and an older session never deletes pins or forgets profiles | no | unreviewed |
| PR #4528 (ca22611c2) | ? | Page full screen: the page's picture keeps its shape while the window grows | no | unreviewed |
| PR #4532 (44dfa891c) | ? | Pills and badges: labels centre their capitals | no | unreviewed |
| PR #4535 (65de1ce36) | ? | Phone: Site Settings opens inside the page menu with the site's zoom, Night Shade and Desktop Site, and the deck menu gets History, Bookmarks and Downloads | no | unreviewed |
| PR #4536 (e5109f0aa) | ? | Android: page-made downloads save, and the failure toast is readable and says why | no | unreviewed |
| PR #4559 (fb0d6f5b8) | ? | Android: Back on a link another app opened closes its tab and returns to that app | no | unreviewed |
| PR #4562 (ce2990b94) | ? | Windows engine: shortcuts work while a page has focus | no | unreviewed |
| PR #4565 (aac043a93) | ? | Linux: the update notice stops sending people to an AUR package that doesn't exist | no | unreviewed |
| PR #4580 (1dd7b9831) | ? | iPhone: a card opened from the deck waits for its page to be on screen, so the deck no longer shows through | no | unreviewed |
| PR #4582 (c9b033f5b) | ? | Windows engine: extension toolbar buttons open their popups | no | unreviewed |
| PR #4591 (fee8d525f) | ? | Windows WebUI: Find in page and Reading Mode work again (tab.command find, stopFinding, evaluate) | no | unreviewed |
| PR #4607 (44820d825) | ? | iPhone: Spaces is the deck's bottom-left button with sync on, and the Incognito switch moves to the header | no | unreviewed |
| PR #4610 (8a6c25b39) | ? | Zoom: every ⌘ + mouse-wheel click zooms one step, slow or quick | no | unreviewed |
| PR #4637 (901e9cbdf) | ? | Sync folder recovery: never writes into a folder that came back, leaves nothing behind when creation fails, and reports a vanished folder or chain mid-cycle | no | unreviewed |
| PR #4664 (60094bb24) | ? | Phone: page loading fills the bottom address capsule with a smooth wash instead of a line at the top | no | unreviewed |
| PR #4669 (becd23fd1) | ? | Mac engine: dangling Unretained pointers dump instead of crashing; soft navigation time-origin trap fixed | no | unreviewed |
| PR #4673 (ebc661af4) | ? | Sign-in carry: a cookie carried into Chromium keeps Chromium's SameSite | no | unreviewed |
| PR #4674 (3a4be3d03) | ? | ardia command: an engine self-stop is never the person's Off, and a held tab stays in its engine | no | unreviewed |
| PR #4683 (e0b79a194) | ? | Android: compact NetworkRule flags, strings, and domain arrays | no | unreviewed |
| PR #4687 (71a7c7820) | ? | Windows WebUI: default-profile links open, page full screen works and exits in every profile | no | unreviewed |
| PR #4688 (a740a22d7) | ? | Sync: a password replace changes only the copies holding the saved password | no | unreviewed |
| PR #4693 (1ec5b5679) | ? | Engines: pin Mac arm64 engine 466f40d33ad6 and re-pack the mac/arm64 series base (#4298, #4318) | no | unreviewed |
| PR #4696 (e4a9b8d76) | ? | Windows: move the Chromium profiles and their os_crypt key from the RNW shell | no | unreviewed |
| PR #4699 (c24296745) | ? | Android: enable shrinkResources in release builds with runtime resource check | no | unreviewed |
| PR #4700 (2743a6038) | ? | Android: add startup ART Baseline Profile and generator script | no | unreviewed |
| PR #4704 (039c4b13b) | ? | Sync: replaces name what the engine held, and the Mac replaces in place | no | unreviewed |
| PR #4709 (bd0c21ec9) | ? | Windows engine on Linux: steps 2, 5 and 6 remount the toolchain view when it's gone | no | unreviewed |
| PR #4722 (bb9cf52f4) | ? | Sync: read both password stores and sync the newest copy of a login; replace long saved passwords on Linux | no | unreviewed |
| PR #4726 (16482faf9) | ? | Series base: extend the pinned archive with pristine Chromium files instead of re-packing | no | unreviewed |
| PR #4729 (e57a769f6) | ? | iPhone: a launch sheet closes the search panel first, so its field can't raise the keyboard under the sheet | no | unreviewed |
| PR #4734 (9bc291f32) | ? | Phone: capture a whole page through the system screenshot (Full Page on iPhone, Capture more on Android) | no | unreviewed |
| PR #4741 (921416275) | ? | iPhone: the summary's bottom bar floats like the browse bar, with Share, the page's host and Close | no | unreviewed |
| PR #4745 (95eff1aae) | ? | Phone: pod install stops when apps/phone has no node_modules | no | unreviewed |
| PR #4750 (01ae19f42) | ? | iPhone: run the filter lists' scriptlet that stops allrecipes.com putting its ads back | no | unreviewed |
| PR #4763 (b519cb1da) | ? | Phone: Site Settings rises over the page menu at once, full height, with less text | no | unreviewed |
| PR #4767 (55146e451) | ? | Sync tests: a pin choice made in the same millisecond as the synced tile still wins a rebase | no | unreviewed |
| PR #4782 (caea97c52) | ? | Sync: the session takes a new mark only after sync.json saves it, and starting over saves sync.json before clearing anything | no | unreviewed |
| PR #4804 (f1c8e4ce1) | ? | Bugfix: keep SameSite on page-free WebKit cookie imports | no | unreviewed |
| PR #4811 (71b242d7c) | ? | Engine CI: incremental engine builds on Blacksmith, PR engines for vouched contributors | no | unreviewed |
| PR #4812 (e5e46a614) | ? | Tab strip: Simple and Genius behaviour modes for tabs across the top | no | unreviewed |
| PR #4818 (5d844455b) | ? | iPhone: keep videos playing when you leave, with Picture in Picture, a mini player and their settings | no | unreviewed |
| PR #4820 (8048004c5) | ? | App icon: the picked icon shows in Finder, Raycast and Spotlight, not just the Dock | no | unreviewed |
| PR #4833 (03ebda48a) | ? | Phone: the glass hairline and the download glyphs are no longer cut by their own bounds | no | unreviewed |
| PR #4841 (e16e5087f) | ? | Fix chrome://settings routing to Chromium | no | unreviewed |
| PR #4845 (621679fe8) | ? | iPhone: stop asking an inline video to float on leaving, which left Picture in Picture stuck and the tabs blank | no | unreviewed |
| PR #4869 (ecbc138f0) | ? | Keep traffic lights steady during onboarding frame preview | no | unreviewed |
| PR #4886 (4e858fc0c) | ? | Release: ship the GPUI app as the Mac nightly | no | unreviewed |
| PR #4890 (79076c299) | ? | iPhone device builds: each one shows its own build number | no | unreviewed |
| PR #4892 (eaab1a6b2) | ? | Phones: reject many more cookie banners, and Night Shade shades dark grey | no | unreviewed |
| PR #4896 (0bdb8ed69) | ? | iPhone Classic: dark buttons are a raised grey, not pitch black | no | unreviewed |
| PR #4904 (e67bace32) | ? | GPUI port: land feat/gpui-port on main as the Mac app | no | unreviewed |
| PR #4907 (9fc8343c7) | ? | iPhone mini player: concentric artwork corners, title over channel, one icon stroke | no | unreviewed |
| PR #4944 (d067a38ab) | ? | Phone: the mini player's beside place stays one real view while its touches switch off | no | unreviewed |
| PR #4953 (be4e78763) | ? | Checks runs the phone's typecheck, node tests and jest render suites | no | unreviewed |
| PR #4963 (d06a6d164) | ? | iPhone: a blank probe taken before a scroll is dropped instead of rehosting the page | no | unreviewed |
| PR #4978 (bfa3af969) | ? | Linux: Hidden Elements on This Site has no default key, so Ctrl+Shift+U types Unicode again | no | unreviewed |
| PR #4980 (500adc561) | ? | Command bar: suggest typed addresses that redirect to another site | no | unreviewed |
| PR #4982 (afa6bf7bf) | ? | iPhone page menu: its outer corners follow the sheet, like the Site Settings card's | no | unreviewed |
| PR #4990 (01e54382d) | ? | Phones: Glass is the phone's own interface style, so a Mac on Classic no longer takes the glass away | no | unreviewed |
| PR #4996 (da05af29c) | ? | Phone: perf-hillclimb harness and rater brief for the motion and speed hillclimb | no | unreviewed |
| PR #5000 (e74ed71d2) | ? | Phone: load swipe neighbours ahead so a tab switch lands on its page, and probe tab switches | no | unreviewed |
| PR #5002 (505bb2eed) | ? | Android: Settings bar buttons, headers and tint, and the page menu, match iPhone | no | unreviewed |
| PR #5004 (3324050ec) | ? | Android: the consent-race test waits on the write's lock instead of timed joins | no | unreviewed |
| PR #5006 (897b200d0) | ? | Phone: cold start and resume stay out of the first frames, and the launch and sheet probes record | no | unreviewed |
| PR #5009 (d6083287d) | ? | Sidebar: the mouse's back and forward buttons switch profiles | no | unreviewed |
| PR #5015 (15d17ce41) | ? | Phone: a tab switch renders only what changed | no | unreviewed |
| PR #5018 (727cba154) | ? | perf-hillclimb: refuse an APK that isn't the lab app the harness drives | no | unreviewed |
| PR #5031 (06a51dc20) | ? | perf-hillclimb: parse Android's frame probe again, Settings row for the new design | no | unreviewed |
| PR #5047 (f132a102c) | ? | perf-hillclimb: proven iPhone timelines, usable-page timing, release times, and windows checked against the app | no | unreviewed |
| PR #5064 (46df1f9bd) | ? | Mac shell: a private window opened into full screen puts Hide Tabs at the full-screen spot | no | unreviewed |
| PR #5068 (5351d71f8) | ? | GPUI launch queue: a queued link stays queued until the running Ardia takes it | no | unreviewed |
| PR #5070 (b8eeaa440) | ? | Release: cache Linux apt packages, build Sparkle deltas side by side | no | unreviewed |
| PR #5080 (3cdad620e) | ? | Engine seed: start on Blacksmith's images and keep a failed chunk's work | no | unreviewed |
| PR #5105 (5877425a3) | ? | GPUI engine API v2: one C ABI for Linux and Windows | no | unreviewed |
| PR #5118 (ad052dc95) | ? | GPUI on Linux and Windows runs attached to the host's loop and hosts native child windows | no | unreviewed |
| PR #5124 (bd1ac0268) | ? | Engine CI: a branch keeps its own build across runs, failed ones included | no | unreviewed |
| PR #5127 (01c2bd1ee) | ? | Engine seed: install libfuse2t64 for the Windows toolchain's ciopfs | no | unreviewed |
| PR #5136 (81f20f5af) | ? | Engine CI: install the Windows toolchain's packages in every Windows job | no | unreviewed |
| PR #5151 (99d90bf3c) | ? | Rust CI: core-rs tests off the fsync bottleneck, reuse the built xcframework, push-only caches, cache-trust check | no | unreviewed |
| PR #5156 (fe083f6f9) | ? | native-bench: gate the GPUI app against a React Native release | no | unreviewed |
| PR #5168 (5201a84e3) | ? | GPUI CI: race lab in its own test lane, one cache per Cargo.lock saved by main's pushes | no | unreviewed |
| PR #5173 (5afa2670c) | ? | Engine seed (Mac): install the Metal toolchain, and save only a built chunk as finished | no | unreviewed |
| PR #5174 (6f57b5dea) | ? | App icon: the Default icon gets a tinted fill, so macOS Tinted no longer shows a near-black plate | no | unreviewed |
| PR #5175 (316073f6b) | ? | GPUI: fix profile-swipe lag on large profiles, add a deterministic scale gate | no | skipped-needs-probe (from results/rust_app_core.md) |
| PR #5176 (70fc4f2b6) | ? | GPUI WebKit: certificate challenges answer on the main thread, trusts are released on every path, the pump closes at quit, extension reads walk by descriptor | no | unreviewed |
| PR #5179 (9d698d041) | ? | Engine CI: keep the branch overlay at /home/runner/engine-overlay | no | unreviewed |
| PR #5184 (62ab935a5) | ? | GPUI sync and launch queue: settings commit only themselves and answer when they land, Stop Sync reports what happened, honest queue counts, compaction measures first, old files hold only their owner's key | no | unreviewed |
| PR #5185 (9667ce6e2) | ? | GPUI sidebar bug bash: page focus, rename typing, Top Apps drops, symbol icons, tab hold timing | no | skipped-needs-probe (from results/rust_app_core.md) |
| PR #5187 (bb415b176) | ? | Engine CI (Mac): install zstd before any cache step | no | unreviewed |
| PR #5191 (7c3ffebbd) | ? | GPUI text fields: AppKit's standard editing keys in every TextInput | no | unreviewed |
| PR #5195 (ba22daa9b) | ? | Engine CI (Mac): carry the Mac tree as Actions artifacts | no | unreviewed |
| PR #5199 (efa00bcc2) | ? | GPUI: hourly update checks after an update, stale downloads replaced, and a glowing Update button | no | unreviewed |
| PR #5205 (6dc168ebb) | ? | GPUI bug bash, settings-media: config.json no longer overrides Settings, Translate button, ⌃Tab note | no | skipped-needs-probe (from results/rust_app_core.md) |
| PR #5207 (71ea180e7) | ? | GPUI: page fullscreen and keyboard focus match the old app | no | unreviewed |
| PR #5210 (a0c960281) | ? | GPUI: the Top Apps calendar countdown pill uses the old sidebar badge fill | no | unreviewed |
| PR #5212 (68b653fc3) | ? | GPUI windows: closing a window that holds background pages no longer crashes | no | unreviewed |
| PR #5213 (da0834656) | ? | GPUI tabs: a reopened tab keeps its Back history at the next launch and the next reopen | no | unreviewed |
| PR #5214 (63061b5d0) | ? | Delete the React Native Mac app now that GPUI is the Mac app | no | skipped-needs-probe (from results/patches_rows.md) |
| PR #5217 (ac3ce6bb8) | ? | GPUI app icon: web notifications show the picked icon | no | unreviewed |
| PR #5218 (7650088bf) | ? | GPUI downloads: downloads show in their profile's windows, and a private window's downloads keep running | no | unreviewed |
| PR #5219 (c792872de) | ? | GPUI site data tests: each carry test works in a profile of its own | no | unreviewed |
| PR #5220 (2017cc381) | ? | GPUI swipe back: take the page's swipes from Chromium, unclip the capsule's shadow | no | unreviewed |
| PR #5221 (cca131e0c) | ? | GPUI profiles: the window colour follows the pager across every page it passes | no | unreviewed |
| PR #5222 (0abf9338f) | ? | GPUI sidebar: a one-colour logo is drawn white on its selected tile without glass | no | unreviewed |
| PR #5223 (8307da08a) | ? | GPUI toasts: the fill and border sit on the hudWindow material, not under it | no | unreviewed |
| PR #5224 (887c3cc8e) | ? | GPUI profiles: holding Option in the Profiles menus opens a profile in a new window | no | unreviewed |
| PR #5225 (0c5e5dd8c) | ? | GPUI accessibility: Reduce Motion stills the sidebar rows, pill, scope pulse, player and anon card | no | unreviewed |
| PR #5226 (5aa35468e) | ? | GPUI sync: a long sync error wraps under the Sync group | no | unreviewed |
| PR #5227 (669e8a220) | ? | GPUI Peek: clean bottom corners with a thin frame; a pinch that ends off the card settles | no | unreviewed |
| PR #5228 (ad87342d0) | ? | GPUI profiles: the profile switcher answers on the press | no | unreviewed |
| PR #5229 (5ee1e2c5f) | ? | GPUI command bar: sidebar and address-field swipes go through the New Tab command bar | no | unreviewed |
| PR #5230 (e8ad1a5dd) | ? | GPUI profiles: the sidebar profile menu checks the colour of a themed profile | no | unreviewed |
| PR #5232 (0d02d2912) | ? | GPUI menu bar: checkmarks, greyed items, live titles, Bookmarks/Extensions/History lists | no | unreviewed |
| PR #5240 (f5caba93f) | ? | GPUI Little Ardia: a press on the bar leaves keyboard focus on the page | no | unreviewed |
| PR #5241 (9eea68e9e) | ? | GPUI top strip: a group chip draws the group's own icon | no | unreviewed |
| PR #5245 (f82b1eeb8) | ? | Engine CI (Mac): wait for the downloaded Metal toolchain to mount | no | unreviewed |
| PR #5248 (a29600a88) | ? | Engine CI (Mac): retry the Metal toolchain download | no | unreviewed |
| PR #5253 (57162f7c6) | ? | GPUI menus: ⌃Tab and the other hidden menu shortcuts fire again | no | unreviewed |
| PR #5254 (960ff05fe) | ? | ⌃Tab: a link opened in the background keeps its place behind the tab it came from | no | unreviewed |
| PR #5257 (4c04145be) | ? | GPUI selection search bar: a scroll over it hides it | no | unreviewed |
| PR #5258 (95eb8ef4d) | ? | Android lab APK carries its bundle source map; hermes-profile names profile frames | no | unreviewed |
| PR #5261 (72e1235df) | ? | Engine CI: a failed or stopped main build keeps its work | no | unreviewed |
| PR #5263 (b16643ec0) | ? | iPhone: launch screen and first frames take the backdrop's colour, not white | no | unreviewed |
| PR #5267 (ef46b9c59) | ? | GPUI: live folders share an in-flight source fetch; idle-profile unloader keeps profiles holding CLI tabs | no | unreviewed |
| PR #5268 (ae9fa61d9) | ? | GPUI: automation approval toast held until a window exists; 1Password pairing toast after its extension installs | no | unreviewed |
| PR #5269 (3767d9ab4) | ? | GPUI: native messaging hosts for password-manager apps | no | unreviewed |
| PR #5270 (57d7e2cc1) | ? | GPUI: match a page's new tab to the clicked link; blocked links open behind; Hide Element from the page menu | no | unreviewed |
| PR #5271 (0241ffe04) | ? | Android glass: a shared scale behind the sheet no longer re-blurs every glass each frame | no | unreviewed |
| PR #5273 (92e6a4f01) | ? | Android deck: stop the blobs while the standby deck is parked off screen | no | unreviewed |
| PR #5274 (6444a2226) | ? | GPUI: a WebKit page's Copy Link Address copies the link without trackers | no | unreviewed |
| PR #5275 (40046ff47) | ? | GPUI: plugin afterUpdate commands, old ardia install adoption, legacy official approvals, group.create URLs | no | unreviewed |
| PR #5278 (2a2f4fe52) | ? | GPUI telemetry: send the recent built-in pages with native crashes | no | unreviewed |
| PR #5279 (3ca633eb1) | ? | GPUI Sleep Tab: record which protection kept a menu sleep awake | no | unreviewed |
| PR #5283 (43eb74468) | ? | GPUI: a tab Chromium selects by itself is selected in the sidebar | no | unreviewed |
| PR #5284 (5801a340e) | ? | GPUI: tear tabs off into a new window, hand parked pins on at close | no | unreviewed |
| PR #5287 (20f877b1f) | ? | GPUI Settings › Shortcuts: search matches command-bar keywords | no | skipped-needs-probe (from results/rust_app_core.md) |
| PR #5288 (c08216e11) | ? | GPUI sidebar: hover held while the list scrolls; extensions in the sidebar field | no | unreviewed |
| PR #5289 (4f37bb38d) | ? | GPUI Tab Switcher: page pictures, wheel scrolling, close-row key, release under a menu | no | unreviewed |
| PR #5291 (c72624d6d) | ? | Linux CI: apt caches are saved only by pushes and dispatched runs | no | unreviewed |
| PR #5305 (399cfe76c) | ? | guard-git: refuse a push that leaves a generated copy stale or breaks the house conventions | no | unreviewed |
| PR #5309 (89fa0a1c3) | ? | Android: + reveals the search sheet whole, laid out for the keyboard, with its waiting field parked | no | unreviewed |
| PR #5310 (68f891700) | ? | iPhone glass rests on a still page | no | unreviewed |
| PR #5314 (6ef682bfd) | ? | GPUI sidebar: an emoji in a group name is drawn once | no | unreviewed |
| PR #5317 (99d096716) | ? | Scripts: no early-exit readers under pipefail, and a check that keeps it so | no | unreviewed |
| PR #5323 (de4df2ec3) | ? | run: read a file's size with wc, so a CI snapshot works on Linux | no | unreviewed |
| PR #5330 (bbe779944) | ? | CI: one Metal toolchain install with retries for every workflow | no | unreviewed |
| PR #5340 (cf0922ce0) | ? | Push guard: count CI gpui-checks runs that tested two or more crates | no | unreviewed |
| PR #5342 (b203b0295) | ? | GPUI downloads panel: a floating sidebar's Downloads button anchors the panel beside it | no | unreviewed |
| PR #5344 (47cee0924) | ? | GPUI: Picture in Picture activation hand-back and focus past the PiP | no | unreviewed |
| PR #5352 (4ac4bc60a) | ? | GPUI sidebar: a hover card or calendar preview stays while the pointer heads for it | no | unreviewed |
| PR #5355 (cfb406714) | ? | GPUI site panels: with the address field in the sidebar, a peeking sidebar's panels open beside it | no | unreviewed |
| PR #5357 (2c181b75c) | ? | iPhone: WebKit starts its processes at launch, in parallel with JavaScript | no | unreviewed |
| PR #5365 (c1c783294) | ? | Phone: launch telemetry times the first page drawn | no | unreviewed |
| PR #5366 (5339c1cba) | ? | Android: the deck opens and closes on the iPhone's springs instead of cutting | no | unreviewed |
| PR #5369 (92735cc84) | ? | Phones: Reanimated drops settled views from its props registry, so a React commit stops cloning every view that ever animated | no | unreviewed |
| PR #5372 (2c6a193a6) | ? | guard-git: a pruned CI commit skips its own record, and gpui-checks records unquoted paths | no | unreviewed |
| PR #5373 (c2c87a549) | ? | GPUI onboarding: Reduce Motion lands a section turn at once | no | unreviewed |
| PR #5376 (70870930d) | ? | Kill guard: refuse a kill in the same command as a pid search | no | unreviewed |
| PR #5385 (775afd91b) | ? | GPUI Little Ardia: ⌘O and Open in Ardia open the page in the profile you switched to | no | unreviewed |
| PR #5386 (f31131802) | ? | GPUI: Little Ardia link activation order and hand-off back to the sending app | no | unreviewed |
| PR #5388 (483625f7d) | ? | perf-hillclimb: iPhone memory as phys_footprint, and host load recorded and checked around every scenario | no | unreviewed |
| PR #5389 (96d8ae4b2) | ? | Android: filter rules for frames, images and stylesheets apply to addresses with no file extension | no | unreviewed |
| PR #5392 (22b7048d7) | ? | GPUI sidebar: a tab dragged under the last pinned group can land as a pinned row after it | no | unreviewed |
| PR #5401 (f8cd93945) | ? | GPUI media: the sidebar player's shadow isn't cut, and its close button sits in the card's corner | no | unreviewed |
| PR #5403 (3e8299dab) | ? | iPhone: the page in front stays hosted under the deck, so opening its card again doesn't re-host the web view | no | unreviewed |
| PR #5405 (e4f793d87) | ? | Phone demo seed: every one-time hint and card starts as seen | no | unreviewed |
| PR #5408 (86d170eaf) | ? | Agent brief: how to drive and capture a hidden GPUI build | no | unreviewed |
| PR #5409 (c147a9099) | ? | Preserve deferred sync.json edits and migration recovery | no | unreviewed |
| PR #5418 (0a8551c5b) | ? | Agent scripts: an old copy in a worktree no longer bypasses current rules | no | unreviewed |
| PR #5423 (df65365f4) | ? | Phone: nested corners are concentric on iPhone and Android | no | unreviewed |
| PR #5426 (3f720b1f8) | ? | GPUI Peek: the revealed auto-hide sidebar draws above an open Peek | no | unreviewed |
| PR #5429 (43c1c06ee) | ? | GPUI sidebar: a tab dragged in the auto-hidden sidebar stays a sidebar drag | no | unreviewed |
| PR #5431 (32b05e530) | ? | Agent check: run main's own CI scripts, not the checked-out branch's | no | unreviewed |
| PR #5433 (d88739f09) | ? | Scale gate: step motion_clock by hand; fail when a slowed frame changes the motion | no | unreviewed |
| PR #5440 (815f0ca98) | ? | Android tray: the waiting sheet asks no site for an icon; the reveal does | no | unreviewed |
| PR #5442 (5bdf295d3) | ? | Android tray: the panel frosts only its own height; the part under the keyboard is solid | no | unreviewed |
| PR #5447 (51d03d75d) | ? | Android lab: the frame tracer counts only views a draw actually reached | no | unreviewed |
| PR #5459 (0d471d0c0) | ? | GPUI launch: the first window no longer waits on the calendar or the Dock icon | no | unreviewed |
| PR #5460 (ebf3227bd) | ? | GPUI: Option+Delete in page fields and Option+letters in GPUI fields reach the right input | no | unreviewed |
| PR #5462 (0fc6225cb) | ? | Phone: remove jest and its render tests; phone changes are proven on real phones and simulators | no | unreviewed |
| PR #5463 (cb76e7c33) | ? | Engine API v2: fix post-merge review findings | no | unreviewed |
| PR #5466 (544e56803) | ? | Remove the Linux and Windows web UI until GPUI ships | no | unreviewed |
| PR #5471 (dbf6220fd) | ? | ci-status: one shared CI status cache per Mac, so agents stop polling GitHub | no | unreviewed |
| PR #5473 (4008e7dd7) | ? | GPUI text fields: word stops, double-click and undo caret match NSTextView | no | unreviewed |
| PR #5476 (400d2852f) | ? | Android: Settings waits mounted off screen, so opening and closing it mounts nothing | no | unreviewed |
| PR #5479 (8fe065463) | ? | Acceptance harness: drop a session whose setup timed out on the deadline's budget | no | unreviewed |
| PR #5480 (a0ffe2669) | ? | Engine: a .crx dropped on web content goes through the app's staging path | no | unreviewed |
| PR #5489 (c1343f377) | ? | GPUI automation: approved config.json launchActions run once the first window is up | no | unreviewed |
| PR #5493 (8bb454e6d) | ? | Phone: a card's or the outgoing page's radius is its own animated style | no | unreviewed |
| PR #5499 (6fabc6942) | ? | Engine CI: main publishes engines on its own, and a rerun never replaces a published asset | no | unreviewed |
| PR #5500 (f6f9769c8) | ? | GPUI Settings: each window keeps its own search settle timers | no | unreviewed |
| PR #5504 (58474644d) | ? | iPhone: selecting a tab saves after the switch, not during it | no | unreviewed |
| PR #5505 (f97890e9c) | ? | GPUI text fields: CJK and Thai word stops come from AppKit (NSTextView's own) | no | unreviewed |
| PR #5507 (519005ac5) | ? | Lint: flag mutable process-wide statics in ardia-ui view code | no | unreviewed |
| PR #5516 (2e42c4d65) | ? | Phone: give the sheet background's corner radius its own animated style | no | unreviewed |
| PR #5518 (9000ae18c) | ? | Push guard: a merge of main keeps the record while the branch's own hunks are unchanged | no | unreviewed |
| PR #5523 (230b889bc) | ? | Control socket: DevTools closes, control statuses and finished downloads survive a full engine queue; socket tests get their own scope | no | unreviewed |
| PR #5524 (bdaa44dce) | ? | iPhone: Expo SwiftUI views no longer scan conformances on the main thread when they're created | no | unreviewed |
| PR #5526 (984273434) | ? | GPUI WebKit: right-clicking a WebKit page shows Ardia's menu instead of WebKit's stock one | no | unreviewed |
| PR #5529 (9228361e1) | ? | Phone: the animated-style guard reads shorthand props, and five more styles are split | no | unreviewed |
| PR #5533 (73c8fc6ee) | ? | guard-git: retry a CI lookup GitHub drops, and name it when it keeps failing | no | unreviewed |
| PR #5536 (618b37475) | ? | Cargo slots: half the jobs on the owner's Mac, and a hint for cargo run outside the slots | no | unreviewed |
| PR #5537 (abf0d7517) | ? | GPUI page menu: Search with names and uses the default search engine | no | unreviewed |
| PR #5542 (4b0212114) | ? | Android deck: a deck parked off screen is INVISIBLE, so HWUI skips its tree every frame | no | unreviewed |
| PR #5543 (f7b9f2e3c) | ? | TabStore: a waiting selection stays waiting until a write succeeds | no | unreviewed |
| PR #5549 (494d42798) | ? | perf-hillclimb: a window another process touched is invalid, and adb on a shared phone goes through its turn wrapper | no | unreviewed |
| PR #5550 (54f5db9a4) | ? | GPUI Peek: ⌘W with a Peek open closes only the Peek | no | unreviewed |
| PR #5556 (092bb1b9a) | ? | Phone sync relay test: the stand-in adb lands a late write after a set number of the relay's checks, not after a real sleep | no | unreviewed |
| PR #5558 (32ca95f66) | ? | Linux content blocker: the bridge and the C++ guard refuse what the Mac's hiding-rule check refuses | no | unreviewed |
| PR #5559 (8c40169a6) | ? | GPUI Linux/Windows: pages as native child views (web_slot, focus, hit-testing, reserved keys) | no | unreviewed |
| PR #5560 (97ac24a5e) | ? | GPUI Peek: page commands with a Peek open act on the Peek | no | unreviewed |
| PR #5562 (6584fef41) | ? | GPUI Windows: GPUI draws over page child windows | no | unreviewed |
| PR #5563 (6264df4a7) | ? | Phone: the animated-style guard reads the TypeScript AST instead of scanning text | no | unreviewed |
| PR #5564 (595873175) | ? | locked: the next caller breaks a hold whose command is gone | no | unreviewed |
| PR #5565 (1fae626a5) | ? | GPUI Linux and Windows: the first-start backup refusal dialog, drawn by GPUI | no | unreviewed |
| PR #5568 (14b5629c9) | ? | GPUI menu bar: Edit › Find with Settings in front goes to the Settings search | no | unreviewed |
| PR #5569 (73fdb572c) | ? | GPUI quit and shutdown: delegate wraps, native attempt matching, drain fences, update hold | no | unreviewed |
| PR #5570 (69e2049f7) | ? | Android: pause off-screen TabDeck backdrop animation and pre-draw work | no | unreviewed |
| PR #5571 (e393dc85f) | ? | Android: pause and resume WebViews and timers on foreground transitions | no | unreviewed |
| PR #5572 (db8b313f3) | ? | GPUI media card: a call shows the tab's mute instead of pause and 15 s skips | no | unreviewed |
| PR #5574 (0926937ee) | ? | ci-status: no hanging on a stuck poller, no falling back into a spent API limit | no | unreviewed |
| PR #5577 (9587bcaad) | ? | ci-status: one cache folder per script version | no | unreviewed |
| PR #5580 (6ffb050fd) | ? | Tray row highlight: the rect and the fade are separate animated styles | no | unreviewed |
| PR #5583 (ee3123de5) | ? | CLI snapshot hides values of nodes the DOM read never saw; Ardia refuses a DevTools pipe it would drop | no | unreviewed |
| PR #5586 (9e936344c) | ? | GPUI security: capture auto-accept switches, sign-in tab closes, notification scoping, trusted PiP events | no | unreviewed |
| PR #5587 (e49e2c704) | ? | Engine: Memory Saver rechecks vetoed tabs, favicon peeks never recover the DB, kept-frame counts, bounded touch map | no | unreviewed |
| PR #5605 (190c1418f) | ? | Sync: password writes check and write in one step inside the password store; cold profile loads skip the passkey XPC | no | unreviewed |
| PR #5607 (9e78e4ee3) | ? | GPUI Peek and Little Ardia: a scaled page view shrinks once, through its container layer | no | unreviewed |
| PR #5608 (ef733ef4b) | ? | GPUI Linux/Windows secrets: Secret Service and DPAPI stores, Chromium import keys | no | unreviewed |
| PR #5609 (c1314ced9) | ? | Engine replica: newest cookie of a batch wins, sync writes share Chrome's quota, alarms keep persistence, hosts resolve in any case, clears stop carried storage writes | no | unreviewed |
| PR #5611 (25554bf65) | ? | GPUI sheets: Tab and Shift-Tab reach a sheet's fields and buttons | no | skipped-needs-probe (from results/patches_rows.md) |
| PR #5616 (0f0e732db) | ? | Engine CI: main publishes the Windows arm64 engine and pins prebuilt.json | no | unreviewed |
| PR #5625 (df95fbb12) | ? | GPUI screen share: sidebar rows and pinned tiles carry the share badge, and the share bar reads on one line | no | unreviewed |
| PR #5626 (9316df5b6) | ? | GPUI hidden instances honour allowAudio and allowOcclusion | no | unreviewed |
| PR #5627 (151aeb1b0) | ? | Land gate: one required check that is green only when a PR can land | no | unreviewed |
| PR #5629 (36dbc9fc5) | ? | GPUI profiles: each notch of a horizontal mouse wheel turns one profile page | no | unreviewed |
| PR #5630 (c1a6e9ead) | ? | GPUI theme: a Dark-mode profile theme keeps the window dark; only the sidebar ink flips | no | unreviewed |
| PR #5631 (81b900891) | ? | GPUI Downloads panel: a press outside closes it and still reaches the page | no | unreviewed |
| PR #5633 (61c7306c5) | ? | GPUI sidebar: Back and Forward in the sidebar header open their history menu on right-click or hold | no | unreviewed |
| PR #5634 (24e28e93a) | ? | GPUI Linux/Windows: the app as an engine-loaded library (ArdiaApp entry points, hosted boot, DesktopEngine v2 ops) | no | unreviewed |
| PR #5635 (8c31a51a3) | ? | GPUI hidden instances nudge a window only when it wants a frame | no | unreviewed |
| PR #5638 (7134615b5) | ? | GPUI share picker: no WebKit tab is offered to share | no | unreviewed |
| PR #5639 (e7eb01ea0) | ? | GPUI Hide Element: a rule finds only the picked element, or the pick is turned down | no | unreviewed |
| PR #5640 (2a7e20685) | ? | GPUI Add Site: offer a site's subdomains when the extension asks only for those | no | unreviewed |
| PR #5641 (a0d76e972) | ? | GPUI Linux/Windows: folder watch on inotify and ReadDirectoryChangesW, default browser | no | unreviewed |
| PR #5642 (12a5a4e77) | ? | PR shepherd: retarget landed bases, retry known flakes, merge JSON-only conflicts, flag stalled PRs, publish a PR board | no | unreviewed |
| PR #5648 (76729edb3) | ? | GPUI tab strip: the selected tab stays in view when a group opens or closes | no | unreviewed |
| PR #5649 (e3c638bde) | ? | GPUI hover sidebar: round the material with circular corners, like the cutout above it | no | unreviewed |
| PR #5652 (5d30e2eb1) | ? | GPUI Little Ardia: a tab a page opens just before Expand follows the page into Ardia | no | unreviewed |
| PR #5653 (e6966c1dd) | ? | Peek: with no page frame the bottom corners round like the card's | no | unreviewed |
| PR #5657 (16dbd8f40) | ? | ci-status: a wait never answers for another head | no | unreviewed |
| PR #5658 (1d381b14c) | ? | GPUI WebKit: file upload fields open a file panel again | no | unreviewed |
| PR #5659 (496d87d0a) | ? | Telemetry: a renderer crash keeps the consent of the moment it happened (regression test) | no | unreviewed |
| PR #5661 (d3e5fac5b) | ? | Agents land with auto-merge and read PR state from the board | no | unreviewed |
| PR #5662 (130f442e8) | ? | Off-screen tabs: the cleanup confirms closes and retries; requests reserve their hidden window; empty hidden windows are closed | no | unreviewed |
| PR #5663 (387f3e18c) | ? | GPUI hover sidebar: custom theme colours paint as sRGB, like the docked sidebar | no | unreviewed |
| PR #5665 (348abb933) | ? | GPUI dev builds are named Ardia Dev and wear the old Debug icon; release keeps Ardia | no | unreviewed |
| PR #5667 (94b5dea90) | ? | Docs: Mac engine builds go to mbp2's current tree, not the stale ~/chromium-build | no | unreviewed |
| PR #5669 (8aaf94e05) | ? | GPUI theme: the Go button takes a custom theme's colour instead of the stock pink | no | unreviewed |
| PR #5671 (90a5bed01) | ? | GPUI: a tab switch keeps the page you left up until the new page draws | no | unreviewed |
| PR #5672 (a1895c6e4) | ? | GPUI: tab pictures are taken without resizing the live page | no | unreviewed |
| PR #5675 (ca171489e) | ? | GPUI WebKit: media fault reports in Copy Diagnostics, sweep of history left by a failed clear | no | unreviewed |
| PR #5680 (5b044d671) | ? | Scale gate: real trackpad profile swipes, and timer-driven redraws are watched | no | unreviewed |
| PR #5684 (0321d81d8) | ? | Page full screen reaches the window while ardia browse holds the tab | no | unreviewed |
| PR #5687 (982afeabf) | ? | GPUI Windows: single-instance hand-off and the control protocol over a per-user named pipe | no | unreviewed |
| PR #5691 (0d032215d) | ? | Push guard: a stacked PR is measured against its base branch once that base passed the guard here | no | unreviewed |
| PR #5697 (c4bed63c7) | ? | GPUI profile switcher: the active profile keeps its icon when the others fall back to dots | no | unreviewed |
| PR #5708 (cd0c23d8a) | ? | Docs: a user docs site for Ardia, with a full guide to the ardia command | no | unreviewed |
| PR #5714 (1be496ae1) | ? | Phone: a rule that iPhone and Android get the same features, with the known gaps | no | unreviewed |
| PR #5715 (5f22377f7) | ? | iPhone: document WebKit passkeys and correct entitlement requirements | no | unreviewed |
| PR #5716 (76f930ba6) | ? | GPUI Linux/Windows: Ardia's own notifications reach the desktop | no | unreviewed |
| PR #5717 (b53eacb8e) | ? | GPUI files: Move to Trash puts back a swapped-in file; time plugin start | no | unreviewed |
| PR #5719 (ed671dccf) | ? | Auto PiP: accept plain-http pages in Chromium's eligibility check | no | unreviewed |
| PR #5724 (dd703e08f) | ? | Tabs: Dim title dims unloaded tabs without Fade | no | unreviewed |
| PR #5725 (9fd128025) | ? | Phones: choose the app icon, the Mac's fourteen as Paint and Minimal | no | unreviewed |
| PR #5729 (7bcc74d2c) | ? | Tabs on top: the selected tab's body and feet meet on the same device pixel at every interface size | no | unreviewed |
| PR #5734 (06d9d676f) | ? | GPUI file reads: open once, check the opened file, read it with a bound | no | unreviewed |
| PR #5740 (c6337fa00) | ? | GPUI: middle-clicking Reload duplicates the tab | no | unreviewed |
| PR #5741 (a233b9b62) | ? | GPUI images: decode web images through ImageIO thumbnails, bound animations by canvas | no | unreviewed |
| PR #5743 (ec14d33a6) | ? | iPhone: fill synced passwords inside Ardia | no | unreviewed |
| PR #5745 (b1150b99a) | ? | History: redirects and late titles are no longer counted as missed changes | no | unreviewed |
| PR #5751 (d3ac3a43b) | ? | Linux glass: closed menus and the command bar no longer leave a ghost in the address field and tiles | no | unreviewed |
| PR #5760 (23f8fc958) | ? | GPUI: the app icon follows macOS's Dark, Clear and Tinted icon styles | no | unreviewed |
| PR #5762 (797117aff) | ? | GPUI: a ⌘-clicked link opens in the space it was clicked in, not the last one | no | unreviewed |
| PR #5771 (f98b3b56d) | ? | Android: fill the desktop's synced passwords in Ardia's own tabs | no | unreviewed |
| PR #5779 (804013866) | ? | GPUI windows: Settings and Little Ardia float under tiling window managers again (AXDialog / AXSystemFloatingWindow) | no | unreviewed |
| PR #5788 (98a36ac06) | ? | Android: run scriptlet filter rules, so sites that put blocked ads back stay blocked | no | unreviewed |
| PR #5793 (45b773509) | ? | Reopen Closed Tab: a tab closed from a group goes back to its old place in the group | no | unreviewed |
| PR #5798 (7c75a0c6c) | ? | GPUI profiles: switching with ⌃1 / ⌃2 slides the sidebar pages again | no | unreviewed |
| PR #5801 (5c53833ec) | ? | GPUI Tab Switcher: a switcher bound to ⌥› stays up while ⌥ is held and commits on release | no | unreviewed |
| PR #5807 (d5e2fcac7) | ? | Land gate: a PR lands only after its author adds the land label | no | unreviewed |
| PR #5819 (c9c476d2e) | ? | Browse for Me reads only the public web | no | unreviewed |
| PR #5821 (71ba8d166) | ? | GitHub live folders renew their device sign-in instead of asking to reconnect | no | unreviewed |
| PR #5824 (b1e724a47) | ? | #5586 follow-ups: notification icon files, test-build auto-accept, switches after --, sign-in interception out | no | unreviewed |
| PR #5827 (46cb48cf8) | ? | ardia-profile: a period change and a start on the same clock reading no longer tie | no | unreviewed |
| PR #5833 (78ce3b003) | ? | Engine replica: every site clear fences carried data; equal cookie times keep the first copy; hosts resolve in any spelling | no | skipped-needs-probe (from results/ts_logic_packages.md) |
| PR #5838 (37f898dd8) | ? | Land: json-merge drops port-fields.json, so the repository tests pass on main again | no | unreviewed |
| PR #5852 (ba19876fb) | ? | Android Talk to Me: the text an answer is read as, and the raise-to-ear rules | no | unreviewed |
| PR #5857 (daa18fbe6) | ? | feat(bot): search Discord, current source, and GitHub | no | unreviewed |
| PR #5861 (5745f15e5) | ? | GPUI sidebar: remove strike-through lines on unloaded tabs, keep dimmed title | no | unreviewed |
| PR #5864 (ae5de4845) | ? | GPUI tests: fix folder_watch missing-folder FSEvents, isolate new_tab_links counts, and share one timer thread | no | unreviewed |
| PR #5865 (2b1e2a977) | ? | Git, CI and tooling bundle: Linux/Windows GPUI CI, pattern lints, agent guards, nightly perf gate, pipefail release scripts and prebuilt engine row | no | unreviewed |
| PR #5868 (6076107ca) | ? | Checks: the repository job starts on apps/docs, so the repository tests pass on main again | no | unreviewed |
| PR #5869 (654edb8f2) | ? | GPUI Little Ardia: drop the address bar down from the header field | no | unreviewed |
| PR #5875 (2fb73ed7f) | ? | Fix the sync store lock and parallel GPUI test flakes | no | skipped-needs-probe (from results/rust_app_core.md) |
| PR #5877 (f93fa9d4c) | ? | GPUI Little Ardia: autofocus search bar on blank open and close on Escape | no | unreviewed |
| PR #5880 (c8006306d) | ? | GPUI CI: run portable checks in parallel with macOS verification | no | unreviewed |
| PR #5883 (99f9bb893) | ? | GPUI extensions: fix Chrome Web Store install main-thread deadlock | no | unreviewed |
| PR #5886 (eb3ac8471) | ? | GPUI extensions: refresh pinned toolbar list on registry events and Settings changes | no | unreviewed |
| PR #5889 (a7bcf767f) | ? | Android: keep page audio playing in the background with a media playback service | no | unreviewed |
| PR #5891 (ecce2fb1a) | ? | GPUI: register AdGuard's native messaging host | no | unreviewed |
| PR #5892 (ddaf94b5e) | ? | Keep shared-data spaces bound to live engine profiles | no | covered (from results/rust_state_theme.md) |
| PR #5894 (0c7c679dc) | ? | Downloads: normalize raw Chromium profile paths in desktop slice, GPUI dedup, and control API | no | unreviewed |
| PR #5895 (f3f2dd57d) | ? | GPUI plugins & omnibox: query scoped hooks on empty query/Tab and render SF Symbols on toolbar items | no | unreviewed |
| PR #5896 (e31ec5692) | ? | GPUI DevTools: follow engine dock layout instead of hardcoded right split | no | unreviewed |
| PR #5898 (aedda2931) | ? | GPUI Peek: close Peek on unclaimed Escape from focused page | no | unreviewed |
| PR #5900 (e4692f383) | ? | GPUI Settings: route Site Settings and all deep-link callers to their exact destination | no | unreviewed |
| PR #5902 (9830f8beb) | ? | Let Mac tab discards finish pagehide | no | unreviewed |
| PR #5906 (7b5824718) | ? | Keep independently rotated cookies in their own engine | no | unreviewed |
| PR #5907 (2581b2166) | ? | Fix macOS test regressions left behind after #5214 | no | unreviewed |
| PR #5908 (3e5bb000d) | ? | GPUI downloads: show newest downloads first in the popover and page | no | unreviewed |
| PR #5910 (8c03e5670) | ? | GPUI: keep shared Top Apps engine pages alive across shared-data Space switches | no | unreviewed |
| PR #5911 (7624af095) | ? | Sync: stop unbounded apply-batch growth, compact repeated batches, and bound snapshot memory | no | unreviewed |
| PR #5912 (b0ed6b1b9) | ? | GPUI Downloads panel: keep panel open under modal row menus and verify page focus/one-click passthrough | no | unreviewed |
| PR #5913 (8f7b49afd) | ? | GPUI state: adopt parked pins with unpinned tabs and port session pin guard | no | unreviewed |
| PR #5914 (3bec87238) | ? | GPUI WebKit: fix paused-video click swallowing, fullscreen shortcuts, and 1-click app return | no | unreviewed |
| PR #5915 (df06b57db) | ? | Fix Liquid Glass swipe desync and cache sliding sidebar pages | no | unreviewed |
| PR #5918 (1903eb8f4) | ? | Scope upload arms to the armed tab's committed document and origin | no | unreviewed |
| PR #5922 (ca083f301) | ? | DevTools token connections stay out of private profiles and end with their approval | no | unreviewed |
| PR #5923 (312057eb8) | ? | Horizontal tab strip: fix phantom scroll and add live drag reorder, group, and split | no | unreviewed |
| PR #5925 (a0e12b836) | ? | macOS: fix native window/view lifetime and AppKit NSException crashes | no | unreviewed |
| PR #5926 (7f63df4d2) | ? | Mac PiP: restore two-finger trackpad resizing | no | unreviewed |
| PR #5932 (20ccf2891) | ? | GPUI WebKit: wire PiP return-to-tab, smooth return animation, and autoplay-next PiP | no | unreviewed |
| PR #5940 (ced5b7857) | ? | GPUI perf: cut idle wakeups by 83%, eliminate background polling & sync/extension/watcher storms, fix <host> freeze attribution | no | unreviewed |
| PR #5946 (da44b8243) | ? | GPUI navigation: restore the sidebar’s button animations | no | unreviewed |
| PR #5952 (b5b2be243) | ? | Sync: hold newly arrived extensions off and drop permission approvals | no | unreviewed |
| PR #5957 (d491d5173) | ? | Keep Calendar overlays usable and dark Classic favicons visible | no | unreviewed |
| PR #5958 (32023043f) | ? | Keep a lone Meet tab out of a meeting group | no | unreviewed |
| PR #5959 (2f30c75ff) | ? | Give the Little Ardia global shortcut keyboard focus | no | unreviewed |
| PR #5961 (2beb66c36) | ? | Mac: drag the blank page header to move zero-frame windows | no | unreviewed |
| PR #5962 (d26533d80) | ? | Android: dismiss the pull-to-refresh spinner when the page reloads | no | unreviewed |
| PR #5964 (63e077270) | ? | Keep Chromium sign-ins when inactive WebKit data disappears | no | unreviewed |
| PR #5966 (5be16b229) | ? | Android: the mini player for media playing in another tab, and video that keeps playing there | no | unreviewed |
| PR #5968 (4e5f826b9) | ? | Order nightly release notes by publication date | no | unreviewed |
| PR #5975 (c74f29e4d) | ? | Android Talk to Me: the speech engine, Phonon through a JNI shim | no | unreviewed |
| PR #5977 (0a2a37652) | ? | GPUI: show plugin toolbar items in the sidebar address field | no | unreviewed |
| PR #5986 (c61d6fdad) | ? | Keep local tab drops in their source window | no | unreviewed |
| PR #5994 (939fe9ce9) | ? | GPUI: fix mouse-wheel ⌘-scroll zoom, Air Traffic link wrappers, auto clean-up duplicates, and site search priority | no | skipped-needs-probe (from results/rust_state_theme.md) |
| PR #5997 (b2d4d0d89) | ? | Gate GPUI parity and real-app UX invariants in CI | no | unreviewed |
| PR #5999 (02c4f805a) | ? | Remove loading flashes and unwanted motion in GPUI browser chrome | no | unreviewed |
| PR #6002 (4a08b7c31) | ? | Mac: clear the media card on close and skip hidden New Tab cards in Ctrl+Tab | no | skipped-needs-probe (from results/rust_state_theme.md) |
| PR #6006 (1121c2b89) | ? | Keep sidebar Split View drags aligned with the visible row | no | unreviewed |
| PR #6010 (b73ea877d) | ? | Keep the visible page when dragging from the floating sidebar | no | unreviewed |
| PR #6013 (612fbe511) | ? | Fix GPUI Escape in WebKit Little Ardia/Peek and ardia://extensions/shortcuts | no | unreviewed |
| PR #6015 (843df450a) | ? | Keep shared Top Apps when a pinned sidebar group changes | no | unreviewed |
| PR #6026 (68785d636) | ? | Android: the bar answers after Material You is turned off | no | unreviewed |
| PR #6028 (efc0d711b) | ? | Fix Cmd+W pinned tab close loop and audible pinned tab unload | no | covered (from results/rust_state_theme.md) |
| PR #6030 (565345acb) | ? | Fix GPUI history swipes, sidebar media, and Tab Switcher settings | no | unreviewed |
| PR #6032 (2062cedb6) | ? | Keep incoming and delayed page links in their intended profile | no | unreviewed |
| PR #6035 (3a0909bd7) | ? | Android Liquid Glass: the search sheet arrives instead of cutting in | no | unreviewed |
| PR #6038 (6104df5c4) | ? | GPUI systemic audit: adjacent Escape/routing/control/timer fixes and deterministic invariant suites | no | unreviewed |
| PR #6039 (ff605b649) | ? | Harden Arc full import across GPUI, shared browser state, and Swift core | no | unreviewed |
| PR #6044 (89fdf3820) | ? | Android: hold system splash screen until first React UI frame | no | unreviewed |
| PR #6046 (f9be1dd1d) | ? | Fail GPUI UX invariants on white transition frames | no | unreviewed |
| PR #6054 (5f5451d95) | ? | Fix ardia-profile global test state leak and Linux ETXTBSY executable spawn flake | no | skipped-needs-probe (from results/rust_app_core.md) |
| PR #6056 (b59b63c8e) | ? | Keep GPUI profile themes readable and fitted | no | unreviewed |
| PR #6057 (6de035c7d) | ? | Show Chrome Web Store as the install source in GPUI Settings | no | unreviewed |
| PR #6073 (18fe53281) | ? | GPUI macOS App Icon picker: fix switch crash, default icon preview, and hover lag | no | unreviewed |
| PR #6074 (dae9288c3) | ? | Fix recurring CI test flakes in host_data sync folder probe and bench-sweep teardown | no | skipped-needs-probe (from results/rust_app_core.md) |
| PR #6076 (b2686f835) | ? | Sync: add multi-cycle O(1) growth-bound invariant suite for GPUI SyncEngine and SyncStore | no | skipped-needs-probe (from results/rust_app_core.md) |
| PR #6081 (16aba2112) | ? | GPUI: add deterministic visual/layout/contrast/hover and adversarial importer invariant suites | no | unreviewed |
| PR #6082 (a031a3075) | ? | Fix the shrunken toolbar clipping on hover | no | unreviewed |
| PR #6084 (1f447e94d) | ? | Add deterministic GPUI lifecycle, window, and engine catchers | no | skipped-needs-probe (from results/rust_app_core.md) |
| PR #6092 (a30809f41) | ? | Android scriptlets: a page start retires older request work, and the longest !#if condition holds again | no | unreviewed |
| PR #6095 (116e8ad25) | ? | Fix recurring GPUI CI test flakes and --touched CI fallback empty --crates guard | no | unreviewed |
| PR #6102 (261bb585c) | ? | GPUI bookmarks: fix non-quiescing Chromium sync loop and offload large tree work | no | unreviewed |
| PR #6110 (da1a077e3) | ? | GPUI: open release notes after an app update and track real bundle version | no | skipped-needs-probe (from results/rust_app_core.md) |
| PR #6111 (1a7878cdc) | ? | GPUI: recover unmaterialized tabs on reload and soften active glass tile ring | no | unreviewed |
| PR #6112 (c28afdf1f) | ? | Retire legacy desktop build and release paths | no | unreviewed |
| PR #6114 (5c13e65ac) | ? | GPUI: eliminate search-bar hover flicker on overlay dismissal and add global flicker catcher | no | unreviewed |
| PR #6116 (a503eb1ea) | ? | GPUI macOS: cancel active page trackpad scroll phase before interrupting input or focus loss | no | unreviewed |
| PR #6125 (2a21252dd) | ? | Prune unused Chromium engine patches | no | unreviewed |
| PR #6134 (26d288cc7) | ? | Conventions check: the 600-line native cap counts Android's Kotlin and Java | no | unreviewed |
| PR #6141 (c894ed0bf) | ? | GPUI sidebar: keep pinned folders pinned when reordered above collapsed pinned folders | no | unreviewed |
| PR #6145 (ae2e69505) | ? | GPUI theme editor: make sidebar grain visible on dark themes, preview, and live edits | no | skipped: pre-fix parent has no composite_channel, so the test would fail to compile, not on the invariant; needs a shim decision |
| PR #6147 (19eb4d0b6) | ? | GPUI: preserve tab and folder order on restore, adopt, duplicate, import, and sync | covered by test(ardia-state) fbaf473cb, fails on 19eb4d0b6^ |
| PR #6151 (8f0a2f8f3) | ? | GPUI Settings: fix Incognito Light material appearance, input restyling, and confirmation dialogs | no | unreviewed |
| PR #6158 (e598ac885) | ? | Release empty Mac Browsers and defer private profile teardown | no | unreviewed |
| PR #6161 (645b3fd1a) | ? | Update bookmark sync keys without recreating nodes | no | unreviewed |
| PR #6162 (73360f6b6) | ? | Suppress Windows startup dialogs for background launches | no | unreviewed |
| PR #6167 (b622ba42b) | ? | Keep the CI-status reader test within one poller lifetime | no | unreviewed |
| PR #6174 (0220ca35b) | ? | Send bookmark sync key changes to Chromium in place | no | unreviewed |
| PR #6186 (865fe715c) | ? | macOS PiP: draw the video rim on its clipping layer | no | unreviewed |
| PR #6187 (b911ab1ce) | ? | GPUI: keep Chromium WebUI navigation in the tab | no | unreviewed |
| PR #6188 (3e3329d20) | ? | Little Ardia: focus the main window after promotion | no | unreviewed |
| PR #6189 (400197d02) | ? | Sidebar: page Spaces with unmodified mouse side buttons | no | unreviewed |
| PR #6191 (166278c9e) | ? | GPUI release smoke: run on unlocked macOS 26 runner and harden AX probe | no | unreviewed |
| PR #6192 (a5ff1d9c0) | ? | Fix the GPUI Quit shortcut on Linux and Windows | no | skipped-needs-probe (from results/rust_app_core.md) |
| PR #6193 (dd58a54a4) | ? | GPUI macOS: install hidden menu aliases for secondary and custom shortcuts | no | unreviewed |
| PR #6204 (3bcf3c437) | ? | GPUI: make window frame edges draggable in browser and Little Ardia windows | no | unreviewed |
| PR #6205 (ebcbe0a8f) | ? | Linux engine: libardia_app.so loader, ArdiaEngineApi v2, and X11 child-window hosting | no | unreviewed |
| PR #6212 (f809c54a6) | ? | macOS GPUI: strip release binaries and switch release profile to opt-level=s + fat LTO | no | unreviewed |
| PR #6215 (e2e54726b) | ? | Keep Sync row buttons tied to their devices and profiles | no | unreviewed |
| PR #6217 (6108bb70c) | ? | Preserve bookmark data during sync recovery | no | unreviewed |
| PR #6223 (e1e3e884c) | ? | Android: Talk to Me, with its voice download, setting, listen bar and hold to your ear | no | unreviewed |
| PR #6225 (11a04c0b7) | ? | Eliminate layout shifts (CLS) and scroll jank across apps/site | no | unreviewed |
| PR #6230 (2ada0ce04) | ? | Android: keep video and music playing after leaving Ardia, with its setting | no | unreviewed |
| PR #6244 (0796d951f) | ? | Android: a list regex too deep for the stack is left out, never a cold-start crash | no | unreviewed |
| PR #6250 (07b2133d7) | ? | Phone: preview Appearance and show full page URLs | no | unreviewed |
| PR #6251 (055ef96ba) | ? | Let the auto-hidden sidebar be resized while it peeks out | no | unreviewed |
| PR #6266 (a7ecc1bc2) | ? | Browse for Me: nothing under the answer, and Continue with ChatGPT only where the phone can't answer | no | unreviewed |
| PR #6268 (706ab22f2) | ? | Drop the removed schema step from the docs, run and the push guard | no | unreviewed |
| PR #6279 (166da64eb) | ? | GPUI sidebar: a sleeping tab no longer wakes on hover | no | unreviewed |
| PR #6281 (5ba96c757) | ? | GPUI: a top app's number key does nothing when that top app is shown | no | unreviewed |
| PR #6284 (bd7fdb9fd) | ? | Android: Picture in Picture for a full-screen web video | no | unreviewed |
| PR #6285 (0c9a2d4eb) | ? | Land checks the closing issue itself, and a guard keeps privileged workflows on default-branch code | no | unreviewed |
| PR #6317 (2d82da16c) | ? | iPhone: download Live Activity with progress and Cancel, and notifications that open a finished file or retry a failed one | no | unreviewed |
| PR #6433 (17112c6a7) | ? | Top Apps: the selected tile's ring no longer flickers while the sidebar is resized | no | skipped-needs-probe (from results/rust_app_core.md) |
| PR #6437 (2629da874) | ? | Auto-hide toolbar: collapse right after a scroll down instead of on the next click | no | unreviewed |
| PR #6481 (0b372a51d) | ? | Fix iPhone Talk to Me playback and download copy | no | unreviewed |
| PR #6484 (c9293706b) | ? | Downloads panel arrow matches the panel, focused or not | no | unreviewed |
| PR #6499 (e34a5df83) | ? | Android: polish Material Incognito surfaces and page menu docked bar | no | unreviewed |
| PR #6501 (40b41a9c2) | ? | Synced open tabs: one Mac's clean-up no longer wipes a profile's tabs on another Mac | no | unreviewed |
| PR #6512 (c1b5823f7) | ? | Land by hand on a green gate: auto-merge stays off | no | unreviewed |
| PR #6515 (5797c4697) | ? | Vouch sai0x20charan | no | unreviewed |
| PR #6518 (3b3a0b6e0) | ? | iPhone: a second page swipe during the last one's settle no longer leaves a strip over the page | no | unreviewed |
| PR #6534 (9feba75e6) | ? | Sync Android with the Mac through Google Drive | no | unreviewed |
| PR #6535 (824a430f4) | ? | GPUI macOS: a shortcut on a command with no menu row runs from a focused page | no | unreviewed |
| PR #6555 (b233d5995) | ? | Show page loading as an accent glow and reset it when switching tabs | no | unreviewed |
| PR #6561 (56b2039a9) | ? | Land nudges the PR shepherd and sweep when the board goes stale | no | unreviewed |
| PR #6592 (ccf8983d7) | ? | Linux engine: compile the app host against Chromium 158 | no | unreviewed |
| commit 9feba75e6 | ? | Sync Android with the Mac through Google Drive (#6534) | no | unreviewed |
| commit 3b3a0b6e0 | ? | iPhone: a second page swipe during the last one's settle no longer leaves a strip over the page (#6518) | no | unreviewed |
| commit f98b3b56d | ? | Android: fill the desktop's synced passwords in Ardia's own tabs (#5771) | no | unreviewed |
| commit ec14d33a6 | ? | iPhone: fill synced passwords inside Ardia (#5743) | no | unreviewed |
| commit 14c535fe6 | ? | iPhone: ship the licences of the Rust crates in Talk to Me's PhononCore (#6399) | no | unreviewed |
| commit 0b372a51d | ? | Fix iPhone Talk to Me playback and download copy (#6481) | no | unreviewed |
| commit 2736b33d3 | ? | Merge pull request #6454 from adreastrian/fix/cmd0-resets-pinch | no | unreviewed |
| commit 2d82da16c | ? | iPhone: download Live Activity with progress and Cancel, and notifications that open a finished file or retry a failed one (#6317) | no | unreviewed |
| commit bd7fdb9fd | ? | Android: Picture in Picture for a full-screen web video (#6284) | no | unreviewed |
| commit 2ada0ce04 | ? | Android: keep video and music playing after leaving Ardia, with its setting (#6230) | no | unreviewed |
| commit 6ea6073be | ? | Picture in Picture: a setting makes Close pause the video (#6449) | no | unreviewed |
| commit 17112c6a7 | ? | Top Apps: the selected tile's ring no longer flickers while the sidebar is resized (#6433) | no | skipped-needs-probe (from results/rust_app_core.md) |
| commit 0c9a2d4eb | ? | Land checks the closing issue itself, and a guard keeps privileged workflows on default-branch code (#6285) | no | unreviewed |
| commit ebcbe0a8f | ? | Linux engine: libardia_app.so loader, ArdiaEngineApi v2, and X11 child-window hosting (#6205) | no | unreviewed |
| commit 166da64eb | ? | Merge pull request #6279 from ardia-browser/fix/hover-wake-still-pointer | no | unreviewed |
| commit 5ba96c757 | ? | Merge pull request #6281 from ardia-browser/fix/top-app-number-key-reload | no | unreviewed |
| commit bb93ae290 | ? | Merge remote-tracking branch 'origin/main' into fix/hover-wake-still-pointer | no | unreviewed |
| commit f16312a22 | ? | GPUI: a number key back to a top app under the command bar only switches to it | no | unreviewed |
| commit 4bce425a1 | ? | GPUI sidebar: a sleeping tab wakes only when the pointer moves onto its row | no | unreviewed |
| commit 157db421e | ? | Capture blocks: invalidate selection when a ready frame is replaced | no | unreviewed |
| commit 7193c4035 | ? | Capture blocks: copy exactly the frame on screen, as an area drag does | no | skipped-needs-probe (from results/rust_app_core.md) |
| commit 6449435c2 | ? | Capture blocks: copy a fresh frame only while the chosen block still holds | no | skipped-needs-probe (from results/rust_app_core.md) |
| commit e3648c063 | ? | GPUI: deliver a resize that arrives while App is borrowed once the update ends | no | unreviewed |
| commit afa7ca3f5 | ? | Capture blocks: supply present pointers in refresh regressions | no | unreviewed |
| commit 1000c6a83 | ? | Capture: release the drag before the replacement frame is drawn | no | unreviewed |
| commit e1e3e884c | ? | Android: Talk to Me, with its voice download, setting, listen bar and hold to your ear (#6223) | no | unreviewed |
| commit c225503c3 | ? | Capture blocks: clear departed pointers and keep keys out of an active drag | no | unreviewed |
| commit 7ebbbc7b1 | ? | Capture blocks: one readiness, viewport and generation instead of separate flags | no | unreviewed |
| commit 89fdf3820 | ? | Android: hold system splash screen until first React UI frame (#6044) | no | unreviewed |
| commit a7bcf767f | ? | Android: keep page audio playing in the background with a media playback service (#5889) | no | unreviewed |
| commit ed5975db4 | ? | Capture Full Page copies the whole page, past the window | no | skipped-needs-probe (from results/rust_app_core.md) |
| commit a5ff1d9c0 | ? | Fix the GPUI Quit shortcut on Linux and Windows (#6192) | no | skipped-needs-probe (from results/rust_app_core.md) |
| commit 9d98aedaa | ? | Capture…: hovering outlines the block under the pointer and a click copies it | no | skipped-needs-probe (from results/rust_app_core.md) |
| commit 166278c9e | ? | GPUI release smoke: run on unlocked macOS 26 runner and harden AX probe (#6191) | no | unreviewed |
| commit 19eb4d0b6 | ? | GPUI: preserve tab and folder order on restore, adopt, duplicate, import, and sync (#6147) | covered by test(ardia-state) fbaf473cb, fails on 19eb4d0b6^ |
| commit 261bb585c | ? | GPUI bookmarks: fix non-quiescing Chromium sync loop and offload large tree work (#6102) | no | unreviewed |
| commit 1f447e94d | ? | Add deterministic GPUI lifecycle, window, and engine catchers (#6084) | no | skipped-needs-probe (from results/rust_app_core.md) |
| commit ae2e69505 | ? | GPUI theme editor: make sidebar grain visible on dark themes, preview, and live edits (#6145) | no | skipped: pre-fix parent has no composite_channel, so the test would fail to compile, not on the invariant; needs a shim decision |
| commit da1a077e3 | ? | GPUI: open release notes after an app update and track real bundle version (#6110) | no | skipped-needs-probe (from results/rust_app_core.md) |
| commit c894ed0bf | ? | GPUI sidebar: keep pinned folders pinned when reordered above collapsed pinned folders (#6141) | no | unreviewed |
| commit 1a7878cdc | ? | GPUI: recover unmaterialized tabs on reload and soften active glass tile ring (#6111) | no | unreviewed |
| commit 7d4a69bf9 | ? | Fix state_invariants test after Action::DuplicateTab background field (#5740) | no | skipped-needs-probe (from results/rust_app_core.md) |
| commit 68785d636 | ? | Android: the bar answers after Material You is turned off (#6018) (#6026) | no | unreviewed |
| commit c74f29e4d | ? | Android Talk to Me: the speech engine, Phonon through a JNI shim (#5975) | no | unreviewed |
| commit 5be16b229 | ? | Android: the mini player for media playing in another tab, and video that keeps playing there (#5966) | no | unreviewed |
| commit c28afdf1f | ? | Retire legacy desktop build and release paths (#6112) | no | unreviewed |
| commit 9fd128025 | ? | Phones: choose the app icon, the Mac's fourteen as Paint and Minimal (#5725) | no | unreviewed |
| commit 116e8ad25 | ? | Fix recurring GPUI CI test flakes and --touched CI fallback empty --crates guard (#6095) | no | unreviewed |
| commit 18fe53281 | ? | GPUI macOS App Icon picker: fix switch crash, default icon preview, and hover lag (#6073) | no | unreviewed |
| commit ddaf94b5e | ? | Keep shared-data spaces bound to live engine profiles (#5892) | no | covered (from results/rust_state_theme.md) |
| commit a30809f41 | ? | Android scriptlets: a page start retires older request work, and the longest !#if condition holds again (#6092) | no | unreviewed |
| commit b2686f835 | ? | Sync: add multi-cycle O(1) growth-bound invariant suite for GPUI SyncEngine and SyncStore (#6076) | no | skipped-needs-probe (from results/rust_app_core.md) |
| commit 6104df5c4 | ? | GPUI systemic audit: adjacent Escape/routing/control/timer fixes and deterministic invariant suites (#6038) | no | unreviewed |
| commit a031a3075 | ? | Fix the shrunken toolbar clipping on hover (#6082) | no | unreviewed |
| commit dae9288c3 | ? | Fix recurring CI test flakes in host_data sync folder probe and bench-sweep teardown (#6074) | no | skipped-needs-probe (from results/rust_app_core.md) |
| commit c2c87a549 | ? | GPUI onboarding: Reduce Motion lands a section turn at once (#5373) | no | unreviewed |
| commit 3324050ec | ? | Android: the consent-race test waits on the write's lock, not for a time (#5004) | no | unreviewed |
| commit 5f5451d95 | ? | Fix ardia-profile global test state leak and Linux ETXTBSY executable spawn flake (#6054) | no | skipped-needs-probe (from results/rust_app_core.md) |
| commit 4a08b7c31 | ? | Mac: clear the media card on close and skip hidden New Tab cards in Ctrl+Tab (#6002) | no | skipped-needs-probe (from results/rust_state_theme.md) |
| commit 8c40169a6 | ? | GPUI Linux/Windows: pages as native child views (web_slot, focus, hit-testing, reserved keys) (#5559) | no | unreviewed |
| commit efc0d711b | ? | Fix Cmd+W pinned tab close loop and audible pinned tab unload (#6028) | no | covered (from results/rust_state_theme.md) |
| commit 843df450a | ? | Keep shared Top Apps when a pinned sidebar group changes (#6015) | no | unreviewed |
| commit 20ccf2891 | ? | GPUI WebKit: wire PiP return-to-tab, smooth return animation, and autoplay-next PiP (#5932) | no | unreviewed |
| commit 0d02d2912 | ? | GPUI menu bar: checkmarks, greyed items, live titles, Bookmarks/Extensions/History lists (#5232) | no | unreviewed |
| commit 565345acb | ? | Fix GPUI history swipes, sidebar media, and Tab Switcher settings (#6030) | no | unreviewed |
| commit 8ce57b266 | ? | Parallelize Windows and Linux desktop CI (#6016) | no | unreviewed |
| commit 2b1e2a977 | ? | Git, CI and tooling bundle: Linux/Windows GPUI CI, pattern lints, agent guards, nightly perf gate, pipefail release scripts and prebuilt engine row (#5865) | no | unreviewed |
| commit 612fbe511 | ? | Fix GPUI Escape in WebKit Little Ardia/Peek and ardia://extensions/shortcuts (#6013) | no | unreviewed |
| commit c147a9099 | ? | Preserve deferred sync.json edits and migration recovery (#5409) | no | unreviewed |
| commit b2d4d0d89 | ? | Gate GPUI parity and real-app UX invariants in CI (#5997) | no | unreviewed |
| commit 939fe9ce9 | ? | GPUI: fix scroll zoom, Air Traffic wrappers, auto clean-up duplicates, and site search priority (#5994) | no | skipped-needs-probe (from results/rust_state_theme.md) |
| commit 25554bf65 | ? | GPUI sheets: Tab and Shift-Tab reach a sheet's fields and buttons (#5611) | no | skipped-needs-probe (from results/patches_rows.md) |
| commit 98a36ac06 | ? | Android: run scriptlet filter rules, so sites that put blocked ads back stay blocked (#5788) | no | unreviewed |
| commit 8b21a885f | ? | Remove fixed Codex review round cap in AGENTS.md | no | unreviewed |
| commit b5b2be243 | ? | Sync: hold newly arrived extensions off and drop permission approvals (#5952) | no | unreviewed |
| commit 7624af095 | ? | Sync: stop unbounded apply-batch growth, compact repeated batches, and bound snapshot memory (#5911) | no | unreviewed |
| commit df06b57db | ? | Fix Liquid Glass swipe desync and cache sliding sidebar pages (#5915) | no | unreviewed |
| commit 3bec87238 | ? | GPUI WebKit: fix paused-video click swallowing, fullscreen shortcuts, and 1-click app return (#5914) | no | unreviewed |
| commit a0ffe2669 | ? | Engine: a .crx dropped on web content goes through the app's staging path (#5480) | no | unreviewed |
| commit ca083f301 | ? | DevTools token connections stay out of private profiles and end with their approval (#5922) | no | unreviewed |
| commit 78ce3b003 | ? | Engine replica: every site clear fences carried data; equal cookie times keep the first copy; hosts resolve in any spelling (#5833) | no | skipped-needs-probe (from results/ts_logic_packages.md) |
| commit e49e2c704 | ? | Engine: Memory Saver rechecks vetoed tabs, favicon peeks never recover the DB, kept-frame counts, bounded touch map (#5587) | no | unreviewed |
| commit 76c702003 | ? | Release notes: include latest main fixes for 0.2.50-nightly.3 | no | unreviewed |
| commit 312057eb8 | ? | Horizontal tab strip: fix phantom scroll and add live drag reorder, group, and split (#5923) | no | unreviewed |
| commit a0e12b836 | ? | macOS: fix native window/view lifetime and AppKit NSException crashes (#5925) | no | unreviewed |
| commit ced5b7857 | ? | GPUI perf: cut idle wakeups by 83%, eliminate background polling & sync/extension/watcher storms, fix <host> freeze attribution (#5940) | no | unreviewed |
| commit 99f9bb893 | ? | GPUI extensions: fix Chrome Web Store install main-thread deadlock (#5883) | no | unreviewed |
| commit c8006306d | ? | GPUI CI: run portable checks in parallel with macOS verification (#5880) | no | unreviewed |
| commit b0ed6b1b9 | ? | GPUI Downloads panel: keep panel open under modal row menus and verify page focus/one-click passthrough (#5912) | no | unreviewed |
| commit ae5de4845 | ? | GPUI tests: fix folder_watch missing-folder FSEvents, isolate new_tab_links counts, and share one timer thread (#5864) | no | unreviewed |
| commit 9e78e4ee3 | ? | GPUI Peek and Little Ardia: a scaled page view shrinks once, through its container layer (#5607) | no | unreviewed |
| commit b1e724a47 | ? | #5586 follow-ups: notification icon files, test-build auto-accept, switches after --, sign-in interception out (#5824) | no | unreviewed |
| commit 9830f8beb | ? | Let Mac tab discards finish pagehide (#5902) | no | unreviewed |
| commit 2fb73ed7f | ? | Fix the sync store lock and parallel GPUI test flakes (#5875) | no | skipped-needs-probe (from results/rust_app_core.md) |
| commit 2581b2166 | ? | Fix macOS test regressions left behind after #5214 (#5907) | no | unreviewed |
| commit 230b889bc | ? | Control socket: DevTools closes, control statuses and finished downloads survive a full engine queue; socket tests get their own scope (#5523) | no | unreviewed |
| commit daa18fbe6 | ? | feat(bot): search Discord, current source, and GitHub (#5857) | no | unreviewed |
| commit 63061b5d0 | ? | Delete the React Native Mac app now that GPUI is the Mac app (#5214) | no | skipped-needs-probe (from results/patches_rows.md) |
| commit 70fc4f2b6 | ? | GPUI WebKit: certificate challenges answer on the main thread, trusts are released on every path, the pump closes at quit, extension reads walk by descriptor (#5176) | no | unreviewed |
| commit 23f8fc958 | ? | GPUI: the app icon follows macOS's Dark, Clear and Tinted icon styles (#5760) | no | unreviewed |
| commit 6076107ca | ? | Checks: the repository job starts on apps/docs, so the repository tests pass on main again (#5868) | no | unreviewed |
| commit cd0c23d8a | ? | Docs: a user docs site for Ardia, with a full guide to the ardia command (#5708) | no | unreviewed |
| commit 70870930d | ? | Kill guard: refuse a kill in the same command as a pid search (#5376) | no | unreviewed |
| commit 37f898dd8 | ? | Land: json-merge drops port-fields.json, which is now one file per entry (#5838) | no | unreviewed |
| commit 12a5a4e77 | ? | PR shepherd: retarget landed bases, retry known flakes, merge JSON-only conflicts, flag stalled PRs, publish a PR board (#5642) | no | unreviewed |
| commit 3767d9ab4 | ? | GPUI: native messaging hosts for password-manager apps (#5269) | no | unreviewed |
| commit 151aeb1b0 | ? | Land gate: one required check that is green only when a PR can land (#5627) | no | unreviewed |
| commit 9e936344c | ? | GPUI security: capture auto-accept switches, sign-in tab closes, notification scoping, trusted PiP events (#5586) | no | unreviewed |
| commit c1314ced9 | ? | Engine replica: newest cookie of a batch wins, sync writes share Chrome's quota, alarms keep persistence, hosts resolve in any case, clears stop carried storage writes (#5609) | no | unreviewed |
| commit 0f0e732db | ? | Engine CI: main publishes the Windows arm64 engine and pins prebuilt.json (#5616) | no | unreviewed |
| commit 8c31a51a3 | ? | GPUI hidden instances nudge a window only when it wants a frame (#5635) | no | unreviewed |
| commit 76729edb3 | ? | GPUI tab strip: the selected tab stays in view when a group opens or closes (#5648) | no | unreviewed |
| commit 496d87d0a | ? | Telemetry: a renderer crash keeps the consent of the moment it happened (regression test) (#5659) | no | unreviewed |
| commit 348abb933 | ? | GPUI dev builds are named Ardia Dev and wear the old Debug icon; release keeps Ardia (#5665) | no | unreviewed |
| commit 5b044d671 | ? | Scale gate: real trackpad profile swipes, and timer-driven redraws are watched (#5680) | no | unreviewed |
| commit 797117aff | ? | GPUI: a ⌘-clicked link opens in the space it was clicked in, not the last one (#5762) | no | unreviewed |
| commit ebf3227bd | ? | GPUI: Option+Delete in page fields and Option+letters in GPUI fields reach the right input (#5460) | no | unreviewed |
| commit cb76e7c33 | ? | Engine API v2: fix the post-merge review findings (#5362) (#5463) | no | unreviewed |
| commit ad052dc95 | ? | GPUI on Linux and Windows runs attached to the host's loop and hosts native child windows (#5118) | no | unreviewed |
| commit d3ac3a43b | ? | Linux glass: closed menus and the command bar no longer leave a ghost in the address field and tiles (#5751) | no | unreviewed |
| commit 1be496ae1 | ? | Phone: a rule that iPhone and Android get the same features, with the known gaps (#5714) | no | unreviewed |
| commit 19f4890dd | ? | GPUI tab switcher: ⌃ release, Esc, Return and the arrows work from a focused page or field (#5530) | no | unreviewed |
| commit 4b0212114 | ? | Android deck: a deck parked off screen is INVISIBLE, so HWUI skips its tree every frame (#5542) | no | unreviewed |
| commit 16dbd8f40 | ? | ci-status: a wait never answers for another head (#5657) | no | unreviewed |
| commit df65365f4 | ? | Phone: nested corners are concentric on iPhone and Android (#5423) | no | unreviewed |
| commit 0926937ee | ? | ci-status: no hanging on a stuck poller, no falling back into a spent API limit (#5574) | no | unreviewed |
| commit 595873175 | ? | locked: the next caller breaks a hold whose command is gone (#5564) | no | unreviewed |
| commit 32ca95f66 | ? | Linux content blocker: the bridge and the C++ guard refuse what the Mac's hiding-rule check refuses (#5558) | no | unreviewed |
| commit 06da538aa | ? | AGENTS: a perf loop measures each fix against its base on the device before merge, and re-rates per platform | no | unreviewed |
| commit 40046ff47 | ? | GPUI: plugin afterUpdate commands, old ardia install adoption, legacy official approvals, group.create URLs (#5275) | no | unreviewed |
| commit ee3123de5 | ? | CLI snapshot hides values of nodes the DOM read never saw; Ardia refuses a DevTools pipe it would drop (#5583) | no | unreviewed |
| commit 6264df4a7 | ? | Phone: the animated-style guard reads the TypeScript AST instead of scanning text (#5563) | no | unreviewed |
| commit 598117815 | ? | AGENTS: reproduce and verify UI and input bugs with cua-driver from the start | no | unreviewed |
| commit dfde63c37 | ? | Engine CI: seed the Windows arm64 engine on a macOS runner (#5546) | no | unreviewed |
| commit 092bb1b9a | ? | Phone sync relay test: the stand-in adb lands a late write after a set number of the relay's checks, not after a real sleep (#5555) (#5556) | no | unreviewed |
| commit bdaa44dce | ? | iPhone: Expo SwiftUI views no longer scan conformances on the main thread when they're created (#5524) | no | unreviewed |
| commit d88739f09 | ? | Scale gate: step motion_clock by hand; fail when a slowed frame changes the motion (#5433) | no | unreviewed |
| commit 4f37bb38d | ? | GPUI Tab Switcher: page pictures, wheel scrolling, close-row key, release under a menu (#5289) | no | unreviewed |
| commit 57d7e2cc1 | ? | GPUI: match a page's new tab to the clicked link; blocked links open behind; Hide Element from the page menu (#5270) | no | unreviewed |
| commit dbf6220fd | ? | ci-status: one shared CI status cache per Mac, so agents stop polling GitHub (#5471) | no | unreviewed |
| commit 8fe065463 | ? | Acceptance harness: drop a session whose setup timed out on the deadline's budget (#5479) | no | unreviewed |
| commit c08216e11 | ? | GPUI sidebar: hover held while the list scrolls; extensions in the sidebar field (#5288) | no | unreviewed |
| commit 68f891700 | ? | iPhone glass rests on a still page (#5310) | no | unreviewed |
| commit 99d096716 | ? | Scripts: no early-exit readers under pipefail, and a check that keeps it so (#5317) | no | unreviewed |
| commit 43c1c06ee | ? | GPUI sidebar: a tab dragged in the auto-hidden sidebar stays a sidebar drag (#5429) | no | unreviewed |
| commit ddb3a26e6 | ? | Engine CI (Mac): fast parallel tree fetch, index by fixed name, and Mac builds from a branch dispatch (#5456) | no | unreviewed |
| commit 5201a84e3 | ? | GPUI CI: race lab in its own test lane, one cache per Cargo.lock saved by main's pushes (#5168) | no | unreviewed |
| commit cca131e0c | ? | GPUI profiles: the window colour follows the pager across every page it passes (#5221) | no | unreviewed |
| commit 20f877b1f | ? | GPUI Settings › Shortcuts: search matches command-bar keywords (#5287) | no | skipped-needs-probe (from results/rust_app_core.md) |
| commit f8cd93945 | ? | GPUI media: the sidebar player's shadow isn't cut, and its close button sits in the card's corner (#5401) | no | unreviewed |
| commit 3f720b1f8 | ? | GPUI Peek: the revealed auto-hide sidebar draws above an open Peek (#5426) | no | unreviewed |
| commit fe14acb4f | ? | Lint: flex-text-without-min-width is an error (#5445) | no | unreviewed |
| commit d6083287d | ? | Sidebar: the mouse's back and forward buttons switch profiles (#5009) | no | unreviewed |
| commit 86d170eaf | ? | Agent brief: how to drive and capture a hidden GPUI build (#5408) | no | unreviewed |
| commit 316073f6b | ? | GPUI: fix profile-swipe lag on large profiles, add a deterministic scale gate (#5175) | no | skipped-needs-probe (from results/rust_app_core.md) |
| commit ac3ce6bb8 | ? | GPUI app icon: web notifications show the picked icon (#5217) | no | unreviewed |
| commit 71ea180e7 | ? | GPUI: page fullscreen and keyboard focus match the old app (#5207) | no | unreviewed |
| commit 89fa0a1c3 | ? | Android: + reveals the search sheet whole, laid out for the keyboard, with its waiting field parked (#5309) | no | unreviewed |
| commit bbe779944 | ? | CI: one Metal toolchain install with retries for every workflow (#5324) (#5330) | no | unreviewed |
| commit 669e8a220 | ? | GPUI Peek: clean bottom corners with a thin frame; a pinch that ends off the card settles (#5227) | no | unreviewed |
| commit 399cfe76c | ? | guard-git: refuse a push that leaves a generated copy stale or breaks the house conventions (#5305) | no | unreviewed |
| commit f132a102c | ? | perf-hillclimb: proven iPhone timelines, usable-page timing, release times, and windows checked against the app (#5047) | no | unreviewed |
| commit 5877425a3 | ? | GPUI engine API v2: one C ABI for Linux and Windows (#5105) | no | unreviewed |
| commit fe083f6f9 | ? | native-bench: gate the GPUI app against a React Native release (#5156) | no | unreviewed |
| commit efa00bcc2 | ? | GPUI: hourly update checks after an update, stale downloads replaced, and a glowing Update button (#5199) | no | unreviewed |
| commit 7aa5c7d61 | ? | Push guard: run the newest guard everywhere, gate plain git push, fix the record flake | no | unreviewed |
| commit b591b4919 | ? | site: fix frosted info-card backdrops, glass focus rings, and layout polish | no | unreviewed |
| commit 7c3ffebbd | ? | GPUI text fields: AppKit's standard editing keys in every TextInput (#5191) | no | unreviewed |
| commit 4f41a3092 | ? | AGENTS.md, release skill: owner's answers on mbp1 builds and trying fixes | no | unreviewed |
| commit 9667ce6e2 | ? | GPUI sidebar bug bash: page focus, rename typing, Top Apps drops, symbol icons, tab hold timing (#5185) | no | skipped-needs-probe (from results/rust_app_core.md) |
| commit 7f510be17 | ? | AGENTS.md and release skill: lessons from three days of owner prompts and worker steers | no | unreviewed |
| commit 6dc168ebb | ? | GPUI bug bash, settings-media: config.json no longer overrides Settings, Translate button, ⌃Tab note (#5205) | no | skipped-needs-probe (from results/rust_app_core.md) |
| commit 03f74bb6f | ? | AGENTS.md: run gpui-checks (or clippy on touched crates) before pushing Rust | no | unreviewed |
| commit 891bdd2fc | ? | AGENTS.md: every bug asks why it happened, why it wasn't caught, and where its siblings are | no | unreviewed |
| commit 37417ff89 | ? | ControlPeerTests: strip access lists before removing the scratch folder | no | unreviewed |
| commit 75a3fd670 | ? | build-cache slot-evict: report every slot it can't drop and exit nonzero | no | unreviewed |
| commit 329be6dd7 | ? | GPUI WebKit: a page's waiting pop-up decision is answered when it closes, and a closed or private page never saves tab history | no | unreviewed |
| commit fb1137aa2 | ? | Sync store: an archive records which legacy inputs were folded, so a stop's unfolded archive keeps its key | no | unreviewed |
| commit 574b64db6 | ? | sync store: keep the old key while sealed legacy parts remain, keep unread legacy copies, forget a key only after its chain deletion | no | unreviewed |
| commit 726f1096a | ? | GPUI downloads: Move to Trash moves only the file that was downloaded | no | skipped-needs-probe (from results/rust_app_core.md) |
| commit 4a06dd84c | ? | GPUI WebKit tabs: an event from a page that is no longer the tab's WebKit page is refused, window.close() included | no | unreviewed |
| commit b0a7863f6 | ? | GPUI downloads page: its list's scroll memory goes when its window closes | no | unreviewed |
| commit e1231d983 | ? | GPUI file icons: one worker draws from a short queue, a failed icon is tried again, a late icon can't refill a cleared cache, and every window that shows file icons redraws | no | unreviewed |
| commit 60e21f53c | ? | GPUI downloads: Move to Trash moves only the row and file you chose, and menus and the panel look at files again | no | unreviewed |
| commit 0e9a3d151 | ? | GPUI WebKit: a closed page ends at once, and its window lets go of its view even while the tab stays open | no | unreviewed |
| commit 0ca316cb1 | ? | GPUI WebKit tabs: events queued by a replaced page are dropped, and a popup from another profile's store opens fresh | no | unreviewed |
| commit 711f519c4 | ? | gpui: never let a search start a typed-redirect watch | no | covered (from results/rust_state_theme.md) |
| commit bc4e084e0 | ? | GPUI state: activating another profile's tab leaves the old profile's selection, popover and peek behind | no | covered (from results/rust_state_theme.md) |
| commit a813d72ec | ? | GPUI state: a profile switch focuses the remembered, awake or new tab, not the first parked pin | no | covered (from results/rust_state_theme.md) |
| commit 69c3c35bb | ? | Phone: the Android lab APK builds on CI on dispatch, for when corex's build queue is starved | no | unreviewed |
| commit 0f4852f96 | ? | perf-hillclimb: the video fixture is a silent clip under a new name, so no run plays a tone and no cached audible clip is reused | no | unreviewed |
| commit 2248fd077 | ? | perf-hillclimb: evidence integrity from the second review round | no | unreviewed |
| commit 90ae7e5a7 | ? | perf-hillclimb: one clock per recording, response and settle per input, frame timelines, idle and memory scope | no | unreviewed |
| commit 7e799a6ac | ? | perf-hillclimb: drop the six short fixture pages no scenario opens | no | unreviewed |
| commit 9bc329aa6 | ? | Phone: perf-hillclimb, a fixed motion and speed harness for iPhone and Android with a rater brief | no | unreviewed |
| commit 500adc561 | ? | Merge pull request #4980 from ardia-browser/t3/fix-typed-redirect-suggestions | no | unreviewed |
| commit ecbc138f0 | ? | Merge pull request #4869 from ardia-browser/fix/onboarding-frame-traffic-lights | no | unreviewed |
| commit 2abf33b37 | ? | Command bar: close the remaining ways a typed redirect could be misread | no | skipped-needs-probe (from results/apps_rows_two.md) |
| commit 13108d913 | ? | Release smoke: the signed carry-over runs its copies in the runner's own home | no | unreviewed |
| commit b7ad97200 | ? | GPUI telemetry: clippy fixes in the integrated field groups | no | unreviewed |
| commit d3afd5fad | ? | Command bar: tie typed redirects to the navigation the bar started | no | unreviewed |
| commit b11efee9b | ? | Command bar: settle typed redirects on the typed load's first page | no | unreviewed |
| commit c15ef08a7 | ? | GPUI CRX drops: launch clean-up removes only folders it marked when staging | no | unreviewed |
| commit 2b37fc68a | ? | GPUI boundaries: read Rust adapter impls by tokens, not one-line regexes | no | unreviewed |
| commit 06ba91b97 | ? | Release smoke: the signed carry-over's fake home has the test keychain as its own | no | unreviewed |
| commit abbeb309c | ? | GPUI state: After Closing Tab › Previously Active skips frozen tabs like sleeping ones | no | covered (from results/rust_state_theme.md) |
| commit 6cbc20541 | ? | GPUI downloads: no file checks on every progress tick, and icons and Move to Trash run off the main thread | no | unreviewed |
| commit 0d8209777 | ? | GPUI app: closing a tab or window clears everything the bridge kept for it | no | unreviewed |
| commit 64c678994 | ? | GPUI events pump: a coalesced page update keeps full screen and the requested address | no | unreviewed |
| commit c35ba34b6 | ? | GPUI Live Folders: one feed for every window, and each window's clicks act in that window | no | unreviewed |
| commit a21749561 | ? | GPUI state: a profile switch leaves the old profile's selection, popover and peek behind | no | covered (from results/rust_state_theme.md) |
| commit 8d092feff | ? | GPUI WebKit tabs: a moved tab reopens in its new profile's store, and a tab put to sleep or frozen out of sight closes its page | no | unreviewed |
| commit 44820d825 | ? | iPhone: Spaces is the deck's bottom-left button with sync on, and the Incognito switch moves to the header (#4607) | no | unreviewed |
| commit b14c482c3 | ? | GPUI control socket: airTraffic.*: rules, addRule, updateRule, removeRule, moveRule, setFallback, test | no | unreviewed |
| commit 49d39516f | ? | GPUI control socket: favicons.get from the profile's icon database | no | unreviewed |
| commit 3f6edd882 | ? | GPUI control socket: sharedFolders.list | no | unreviewed |
| commit 5dc143339 | ? | GPUI control socket: spaces.list and tabGroups.list | no | unreviewed |
| commit 1e33f9e49 | ? | iPhone glass: a slow pass while the page loads is no strike, but its time still counts toward the budget | no | unreviewed |
| commit b66b74436 | ? | ardia-telemetry: list plugin_page_files_refused and dropped_crx_refused as port-only counts | no | skipped-needs-probe (from results/rust_app_core.md) |
| commit 648e19824 | ? | GPUI control socket: the engine tab tools and every devtools.* method | no | unreviewed |
| commit adc049378 | ? | GPUI shutdown: a watchdog armed first, a signal-only quit, the store saved even when sync stalls | no | skipped-needs-probe (from results/rust_app_core.md) |
| commit b87e619bc | ? | GPUI boundaries: the Rust detector reads indented, generic and qualified forms | no | unreviewed |
| commit ad8073fa1 | ? | ardia-telemetry: list the three new port-only counts | no | skipped-needs-probe (from results/rust_app_core.md) |
| commit b7fd95e81 | ? | GPUI: links from other apps pass the old app's address allowlist, and Settings links open their pane | no | unreviewed |
| commit 77cff5e53 | ? | ardia-app: last_window and local copy tests use real fixtures | no | unreviewed |
| commit e1e433641 | ? | GPUI control socket: menus.bar, menus.runBar, menus.open, menus.dismiss and menus.choose | no | unreviewed |
| commit 64ef9baac | ? | Boundaries: the socket inventory reads the control_ops method table too | no | unreviewed |
| commit e0389bbec | ? | GPUI control socket: sync and live compile clean; the catalog fixture is read-only | no | unreviewed |
| commit 6bb792549 | ? | GPUI control socket: media.*: list, control | no | unreviewed |
| commit e367f8a5e | ? | GPUI control socket: presets.*: describe, apply | no | unreviewed |
| commit 07ad22947 | ? | GPUI control socket: extensions.*: list, setEnabled, setPinned, reload, uninstall (asks first), install, configure | no | unreviewed |
| commit 0b7cfd1a0 | ? | GPUI control socket: sites.*: origins, get, set, reset, clearData, adBlocker, allowAds, blockAds, zoomLevels, setZoom | no | unreviewed |
| commit a2efa8b86 | ? | GPUI control socket: pins.*: folders, createFolder, renameFolder, removeFolder, addToFolder, removeFromFolder | no | unreviewed |
| commit cab835fdd | ? | GPUI control socket: profiles.*: list, create, update, setLook, reorder, setDefault, delete (asks first) | no | unreviewed |
| commit 4a9513c48 | ? | GPUI control socket: history.*: search with per-connection handles, remove, clear | no | unreviewed |
| commit cf3a919df | ? | GPUI control socket: downloads.*: list, pause, resume, cancel, keep, open, reveal, remove, clear, settings, setSettings | no | unreviewed |
| commit 7a32a8651 | ? | GPUI control socket: bookmarks.*: tree, search, get, add, addFolder, update, move, remove | no | unreviewed |
| commit d240c35d4 | ? | GPUI control socket: settings.* and search.*: get, schema, set, reset; engines, setDefault, add, update, remove | no | unreviewed |
| commit 70feaf00c | ? | GPUI control socket: peek.*: list, open, close, toTab | no | unreviewed |
| commit a801ecb53 | ? | GPUI control socket: splits.*: list, create, separate, removeTab, resize, flip, setOrientation | no | unreviewed |
| commit ea0c2ebec | ? | GPUI control socket: the old app's method catalog as a fixture, and shared area helpers | no | unreviewed |
| commit db38a1aef | ? | GPUI boundaries: the inventory finds the port's Rust entry points, with rows and sink tests | no | unreviewed |
| commit e7da21b3d | ? | GPUI sync vault: read sealed files nonblocking, regular files only, within the core's limit | no | unreviewed |
| commit e16e5087f | ? | Merge pull request #4841 from ardia-browser/fix/chrome-settings-navigation | no | unreviewed |
| commit b525a4d5d | ? | fix: keep Ardia settings URLs on native route | no | unreviewed |
| commit f7f6f091c | ? | Merge remote-tracking branch 'origin/main' into fix/chrome-settings-navigation | no | unreviewed |
| commit 6f04d1f30 | ? | Merge remote-tracking branch 'origin/main' into w114/port-fixes | no | unreviewed |
| commit 71f02afe4 | ? | fix: route typed settings suggestions to Chromium | no | unreviewed |
| commit 96de60a93 | ? | packages/ardiacore: prebuilt Linux engine 079c5eaa10e9 (Chromium 158.0.8127.88 with the SameSite cookie fix) | no | unreviewed |
| commit 497e6a712 | ? | Release review round 5: feeds read as XML, keychain reads checked, the race covers ownership | no | unreviewed |
| commit 6f950f5bc | ? | GPUI: own the profile first, then snapshot it, then open it | no | unreviewed |
| commit d9a9fde1e | ? | Merge remote-tracking branch 'origin/main' into w114/port-fixes | no | unreviewed |
| commit 5cadbb7c4 | ? | GPUI port: Codex round 3 fixes to the start's ownership, the backup and the switch, and the conventions | no | skipped-needs-probe (from results/patches_rows.md) |
| commit abe86cf60 | ? | GPUI nightly: Codex round 3 fixes to the gate, the sign binding, the floor and the readers | no | unreviewed |
| commit 8ddda58a9 | ? | GPUI port: Codex round 2 fixes to the engine lock, the backup and the channel switch | no | unreviewed |
| commit f49d55a81 | ? | GPUI nightly: Codex round 2 fixes to the gate, engine table, floor and carry-over | no | unreviewed |
| commit 79076c299 | ? | iPhone device builds: each one shows its own build number (#4890) | no | unreviewed |
| commit 2cc86e0c6 | ? | GPUI nightly: Codex round 1 fixes to the gate, engine floor and smoke | no | unreviewed |
| commit ba37323d7 | ? | packages/ardiacore: prebuilt engine 30201cf6a789 (Chromium 158.0.8127.88 with #4804's SameSite fix) | no | unreviewed |
| commit 37b3debd6 | ? | GPUI port: app runtime, sync, WebKit, plugins and the menu bridge | no | unreviewed |
| commit eaab1a6b2 | ? | Merge pull request #4892 from ardia-browser/t3/fix-cookie-blocker-night-shade | no | unreviewed |
| commit 18f7bf95b | ? | Tab strip modes: review round from the bots | no | unreviewed |
| commit 3ac830c4f | ? | Tab strip: Simple and Genius behaviour modes for tabs across the top | no | unreviewed |
| commit bcb97f404 | ? | Engine CI: authenticate the Mac index before using it, and tighten the access sync and the store | no | unreviewed |
| commit 6fbdf6d46 | ? | Engine CI: close the review's gaps in the gate, the store, the access sync and the seed | no | unreviewed |
| commit df2338086 | ? | fix: keep chrome settings in chromium | no | unreviewed |
| commit 5d844455b | ? | iPhone: keep videos playing when you leave, with Picture in Picture, a mini player and their settings (#4818) | no | unreviewed |
| commit e386e552d | ? | Phone downloads: only the address bar (a ring while running, a check when done, a warning that stays), failed files with Retry in Downloads, and one bar-width card for every other popup (#4723) | no | unreviewed |
| commit e7a498954 | ? | AGENTS.md: checks cover every layout and mode; Codex wording that avoids the safety stop | no | unreviewed |
| commit f1c8e4ce1 | ? | Merge pull request #4804 from Neved4/fix/page-free-samesite-handoff | no | unreviewed |
| commit b27858363 | ? | Page-free carry: keep SameSite=None and host-only cookies, count it | no | unreviewed |
| commit 9c4bc0166 | ? | Sync: each start-over belongs to its setup, Turn On fails and rolls back when its settings can't save, and new setups take only named checkpoints | no | unreviewed |
| commit ab4822916 | ? | Sync: a reset that couldn't save stays owed, Stop Syncing keeps the key until sync.json records it, and checkpoints name their device | no | unreviewed |
| commit 1ce122696 | ? | Sync: the session takes a new mark only after sync.json saves it, and starting over saves sync.json before clearing anything | no | unreviewed |
| commit 55146e451 | ? | Sync tests: each test Mac stamps its pin choices with its own sync clock, so a same-millisecond choice still wins a rebase (#4767) | no | unreviewed |
| commit 32d7a3fcf | ? | Phone: text on glass and frosted surfaces stays readable over any page, in every look (#4667) | no | unreviewed |
| commit e5109f0aa | ? | Android: page-made downloads save, and the failure toast is readable and says why (#4536) | no | unreviewed |
| commit 9bc291f32 | ? | Phone: capture a whole page through the system screenshot (Full Page on iPhone, Capture more on Android) (#4734) | no | unreviewed |
| commit c24296745 | ? | Merge pull request #4699 from sai0x20charan/fix/android-shrink-resources | no | unreviewed |
| commit e0b79a194 | ? | Merge pull request #4683 from sai0x20charan/fix/android-blocker-rule-memory | no | unreviewed |
| commit b329a1bd8 | ? | Phone: the first search after launch opens without waiting for the keyboard (#4711) | no | unreviewed |
| commit bfb4e39be | ? | Agent tools: scripts/agent/trackpad posts real-path trackpad scrolls to a hidden instance | no | unreviewed |
| commit e4a9b8d76 | ? | Merge pull request #4696 from ardia-browser/fix/win-webui-chromium-profile-migration | no | unreviewed |
| commit 3895f4f44 | ? | Windows migration: a new RNW key resets the plan, an empty plan is never trusted | no | skipped-needs-probe (from results/rust_app_core.md) |
| commit 0d07c159e | ? | AGENTS.md: Codex reviews only risky logic, at most 2 rounds (3 for a high-severity finding), and native changes build the whole app before a push | no | unreviewed |
| commit 6ddecb86e | ? | Windows migration: three more resume cases from the bot reviews | no | skipped-needs-probe (from results/rust_app_core.md) |
| commit ee80eb017 | ? | Windows migration: fresh staging on every try, and keys beside every backup | no | skipped-needs-probe (from results/rust_app_core.md) |
| commit f411fecc9 | ? | iPhone: Settings panes slide in whole, theme picking works like the Mac, only long lists bounce (#4514) | no | unreviewed |
| commit 957cee0d8 | ? | Phone: a page whose engine process ended reloads cleanly when it's shown again (#4510) | no | unreviewed |
| commit 71a7c7820 | ? | Merge pull request #4687 from ardia-browser/fix/win-webui-shell-regressions | no | unreviewed |
| commit 25bd8cc25 | ? | Windows WebUI: tab.create tells an explicit "" profile from none, and a page reset restarts the full-screen count | no | unreviewed |
| commit f04071d2f | ? | Merge remote-tracking branch 'origin/main' into fix/win-webui-shell-regressions | no | unreviewed |
| commit 596a3371c | ? | Windows WebUI: F11 and other exits release every page's full screen, private default windows use Ardia's profile, telemetry counts each event once | no | unreviewed |
| commit c9b033f5b | ? | Merge pull request #4582 from AhmedNSidd/fix/windows-extension-popups | no | unreviewed |
| commit 21dd66ef5 | ? | iPhone: the saved launch look follows the current space, not the last background drawn (#4505) | no | unreviewed |
| commit 3e3b7bf57 | ? | Merge origin/main into fix/windows-extension-popups | no | unreviewed |
| commit 3a4be3d03 | ? | Merge pull request #4674 from ardia-browser/fix/cli-control-socket-4212 | no | unreviewed |
| commit f6c402122 | ? | Merge remote-tracking branch 'origin/main' into fix/win-webui-shell-regressions | no | unreviewed |
| commit ce2990b94 | ? | Merge pull request #4562 from AhmedNSidd/fix/shortcuts-page-focus-companions | no | unreviewed |
| commit cc6e7521e | ? | Merge pull request #4681 from ardia-browser/fix/mac-tab-snapback-4209 | no | unreviewed |
| commit 12146e8bf | ? | Merge origin/main into fix/windows-extension-popups | no | unreviewed |
| commit ebc661af4 | ? | Merge pull request #4673 from ardia-browser/fix/mac-site-logouts-4351 | no | unreviewed |
| commit ff0adfa9a | ? | Merge remote-tracking branch 'origin/main' into fix/shortcuts-page-focus-companions | no | unreviewed |
| commit becd23fd1 | ? | Merge pull request #4669 from ardia-browser/fix/mac-symbolicated-crashes-4298-4318 | no | unreviewed |
| commit b42ea3a5e | ? | Mac tab strip: record which native step sends a late report | no | unreviewed |
| commit 916f56ec9 | ? | Windows WebUI: default-profile links open, page full screen works and exits in every profile | no | unreviewed |
| commit 5f13b9fb2 | ? | Feature switches: read the user's overrides with Chromium's parser, and test the real helper | no | unreviewed |
| commit d0592ef50 | ? | Windows WebUI: bound evaluate's page reply and scope find to the claim | no | unreviewed |
| commit dd2137abb | ? | Mac engine: report dangling Unretained pointers without crashing; soft navigations with an early time origin no longer trap | no | unreviewed |
| commit e81bb76d2 | ? | Merge remote-tracking branch 'origin/bonzai/control-self-stop-inferred' into fix/cli-control-socket-4212 | no | unreviewed |
| commit d4e487fdd | ? | Windows WebUI: answer tab.command find, stopFinding and evaluate | no | unreviewed |
| commit 4b003b910 | ? | AGENTS.md: scratch copies sync with rsync --no-times --checksum | no | unreviewed |
| commit 8e78c77a3 | ? | Merge pull request #3401 from Deepusleepy/fix/thin-page-scroll-bars | no | unreviewed |
| commit 2ca9b5515 | ? | AGENTS.md: delegated agents wait on their background jobs in the same turn | no | unreviewed |
| commit abc096708 | ? | AGENTS.md: parallel agents in one checkout never wait on each other; Codex 400 handling | no | unreviewed |
| commit e67ce8e8f | ? | AGENTS.md: the whole agent system improves and heals itself, not only tests | no | unreviewed |
| commit 6e3345db7 | ? | AGENTS.md: checks improve and heal themselves; drop serviceTier from the Codex target | no | unreviewed |
| commit a8b0396d5 | ? | Scroll bars: keep following the system by default, thin only when chosen | no | unreviewed |
| commit 55945609d | ? | Merge main into fix/thin-page-scroll-bars | no | unreviewed |
| commit cf2eaaf6b | ? | Phone: search suggestions show while you type, the search panel stops redrawing its rows as it opens, and search timing telemetry (#4498) | no | unreviewed |
| commit e98df628a | ? | Phone: web pages keep your Light, Dark or System choice, not the colour theme's, and their loading card matches (#3482) (#4506) | no | unreviewed |
| commit 262ae2749 | ? | iPhone: submit a stable build to the App Store from iOS Release (#4383) | no | unreviewed |
| commit 8a6c25b39 | ? | Zoom: every ⌘ + mouse-wheel click zooms one step, slow or quick (#4610) | no | unreviewed |
| commit a24962308 | ? | Sync: a second Mac waits for its downloads, and an older session never deletes pins or forgets profiles (#4527) | no | unreviewed |
| commit 87df0a52c | ? | Extensions survive a move to a new Mac; a missing report uploader is no longer "offline" (#4524) | no | unreviewed |
| commit 3c8b3967d | ? | Engine crashes: a failed check names its source line and where its task was posted (#4517) | no | unreviewed |
| commit c6872fd9a | ? | Peek and autoplay: Gmail-style links peek from pinned tabs; embedded players ignore the parent's navigating click (#4521) | no | unreviewed |
| commit d5172ea0f | ? | Unpinning a shared folder keeps its tabs in every window (#4411) | no | unreviewed |
| commit 69c660c45 | ? | Ungrouping a shared pinned folder keeps its tabs in every window (#3935) | no | unreviewed |
| commit f3919fc83 | ? | Sidebar, tiling menu, Playing now card and pinned tabs: four fixes from the 4b batch (#4520) | no | unreviewed |
| commit 664bb0029 | ? | WebKit: keep video in full screen when the player enters full screen (#4138) | no | unreviewed |
| commit ca22611c2 | ? | Page full screen: the page's picture keeps its shape while the window grows (#4528) | no | unreviewed |
| commit 4a7d5884f | ? | Command bar: one ↓ moves past held rows; New Tab follows an extension's page (#4519) | no | covered (from results/packages_engine_rest.md) |
| commit 5c6aa4c25 | ? | Linux: a tab closed by tab.close is released and left without error (#4479) | no | unreviewed |
| commit f47cee370 | ? | Hidden sidebar: the edge peeks while the screen is shared in Slack (#4103) | no | unreviewed |
| commit 6d1b30697 | ? | History, sidebar stalls and extension toolbars: stop the work that piles up while batches keep coming (#4516) | no | unreviewed |
| commit 0cfc0eea6 | ? | Merge pull request #4376 from luangjokaj/fix/video-pip-stays-put-for-file-dialogs | no | unreviewed |
| commit 8b507ef6c | ? | Onboarding: the Command Line consent sheet shows when its download finishes, instead of sitting on "Installing…" (#4473) | no | unreviewed |
| commit a48e10111 | ? | Engines and telemetry: back under the 400-line cap | no | unreviewed |
| commit b9c868679 | ? | Ratchet: small.launch.storeKeys back to 44 | no | unreviewed |
| commit ceae550b7 | ? | Phone: + opens search with the space's pinned sites above the field (#4254) | no | unreviewed |
| commit 40b352fb0 | ? | iPhone: Pinch to Summarize follows the fingers, folds the page and writes the summary in line by line (#4385) | no | unreviewed |
| commit 35f6d8754 | ? | Android: check GitHub for a newer APK and offer it in Settings › About (#4389) | no | unreviewed |
| commit 72b8425f4 | ? | Android: inner-scroller pages scroll back up and fold the bottom bar (#4450) | no | unreviewed |
| commit 7371f7323 | ? | Merge remote-tracking branch 'origin/main' into fix/video-pip-stays-put-for-file-dialogs | no | unreviewed |
| commit f4846337a | ? | Engine: pin Chromium 158.0.8127.88 on Helium 0.22.4 | no | unreviewed |
| commit a1780e32d | ? | Merge pull request #4408 from mvanhorn/fix/close-duplicate-tabs | no | unreviewed |
| commit eb0ff4c50 | ? | Merge pull request #4409 from mvanhorn/fix/sort-tabs | no | unreviewed |
| commit c2361b1b0 | ? | Profiles: the + in Settings › Profiles opens Create a Profile again (#4415) | no | unreviewed |
| commit 3ff7b3ec7 | ? | Merge pull request #4405 from ardia-browser/fix/mac-navigation-glyph-weight | no | unreviewed |
| commit 6588cdd84 | ? | Merge pull request #4399 from ardia-browser/fix/remove-new-tab-cleaned-label | no | unreviewed |
| commit fa483061b | ? | Merge remote-tracking branch 'origin/main' into fix/remove-new-tab-cleaned-label | no | unreviewed |
| commit be966e0a3 | ? | Merge pull request #4398 from ardia-browser/fix/tab-menu-button-radius | no | unreviewed |
| commit aa0504a0d | ? | Merge pull request #4401 from ardia-browser/fix/center-tab-close-icon | no | unreviewed |
| commit dcfda60bb | ? | Mac WebUI: Settings closes, Finder launch, native Liquid Glass with native backdrop, Live documents, grain and swipe polish (#4380) | no | unreviewed |
| commit e00f50b61 | ? | Web Liquid Glass: real WebGL2 glass for the demo, Linux, Windows and pre-Tahoe Macs (#4363) (#4371) | no | unreviewed |
| commit deba4c14c | ? | Fix omnibox fast-typing freezes and search suggestion 429 storms (#4369) | no | skipped-needs-probe (from results/patches_rows.md) |
| commit fad6f3af2 | ? | Mac WebUI: native trackpad phases for profile swipes and page back/forward (#4367) | no | unreviewed |
| commit d48dbf9f6 | ? | Mac WebUI: single-border window, smooth profile tints, Show Onboarding, dictation and Retina assets (#4362) | no | unreviewed |
| commit f4d53bb25 | ? | macOS WebUI Wave F: nightly folder icon, native Share and shared folders (#4365) | no | unreviewed |
| commit ed76c14a2 | ? | Mac WebUI Wave D: full native menu bar, Liquid Glass NSPanel popovers and glass surfaces (#4339) (#4357) | no | unreviewed |
| commit 0c11c722e | ? | Mac WebUI: Settings and new windows, ⌘ shortcuts, native traffic lights, glass under the shell, merged sessions (#4336) (#4355) | no | unreviewed |
| commit b5436b0a0 | ? | Mac WebUI Wave E: Downloads, Finder/system APIs, extension views, PiP and deep links (#4340) (#4353) | no | unreviewed |
| commit 533e4a206 | ? | Mac WebUI: native dialogs, quit and window-close lifecycle, real window state (Wave B) (#4348) | no | unreviewed |
| commit a30e35067 | ? | Mac WebUI Wave C: full TabCommand and PageBinding events (#4338) (#4349) | no | unreviewed |
| commit 804035e9c | ? | Fix Retina @2x/@3x assets, choice-card border clip, and theme slider drag (#4345) (#4347) | no | unreviewed |
| commit 4becab774 | ? | Merge pull request #4314 from ardia-browser/t3/commandbar-splitpane-paste-fixes | no | unreviewed |
| commit a964650a4 | ? | macOS WebUI dev engine: Liquid Glass (NSGlassEffectView), native menus, and non-activating NSPanel popovers (#4316) | no | unreviewed |
| commit 35cead28e | ? | Fix demo theme rendering and web/Windows WebGL shader and reduced-motion bugs (#4327) | no | unreviewed |
| commit e7994bf2b | ? | Command bar: a replacement range reaching into the suggestion commits it first, so Undo never strands it | no | skipped-needs-probe (from results/patches_rows.md) |
| commit c115ecd8a | ? | Command bar: explicit replacement ranges keep their meaning; a failed shortcut recording can be retried | no | unreviewed |
| commit ac515045e | ? | Command bar: word, line and IME edits keep the suggestion out of Undo; recording a fallback shortcut saves it | no | unreviewed |
| commit 69e9c6208 | ? | Command bar suggestion stays out of Undo; Auto-hide tabs row records safely, shows conflicts and mouse buttons | no | unreviewed |
| commit 2d5e824f6 | ? | Keyboard Shortcuts finds Auto-Hide Tabs by "sidebar", and its row shows the shortcut you can change | no | unreviewed |
| commit a2c163f5c | ? | Text fields: ⌘Z and ⇧⌘Z undo and redo typing again (Settings search, command bar) | no | skipped-needs-probe (from results/patches_rows.md) |
| commit eaa90573a | ? | Merge pull request #4317 from ardia-browser/t3/fix-mac-crash-symbolication | no | unreviewed |
| commit 55848a528 | ? | Merge pull request #4320 from ardia-browser/t3/batch-page-translation | no | unreviewed |
| commit 412c64c62 | ? | Crash fields and the symbols gate: review fixes for #2371 | no | unreviewed |
| commit 033771b1a | ? | Mac crashes: name how the process ended, fix the RendererStartupHelper CHECK, gate releases on engine symbols (#2371, #4299) | no | unreviewed |
| commit 787f2b070 | ? | Tab switcher: stepping inferred at launch yields to a mode another Mac already synced | no | unreviewed |
| commit 31d9a358a | ? | Tab switcher: single mode records converge, one-direction switcher keys keep stepping, collapsed groups stop at their newest open tab | no | unreviewed |
| commit 296b699e7 | ? | Tab switcher: one stop per collapsed group, each ⌃Tab direction kept, sync order no longer matters | no | unreviewed |
| commit b1bbce89b | ? | Tab switcher: keep both ⌃Tab directions through the upgrade, and fix ⌃W and collapsed groups | no | unreviewed |
| commit 0fd2cd901 | ? | Merge pull request #4300 from ardia-browser/t3/fix-browser-import-regressions | no | unreviewed |
| commit 2fb831e38 | ? | Merge pull request #4306 from ardia-browser/t3/fix-extension-pairing-site-access | no | unreviewed |
| commit 9327159c1 | ? | Merge pull request #4305 from ardia-browser/t3/fix-meet-pip-grouped-bugs | no | unreviewed |
| commit d0747cd50 | ? | Merge pull request #4304 from ardia-browser/t3/peek-dismiss-and-scale-fix | no | unreviewed |
| commit 35b2b6a84 | ? | Merge pull request #4312 from ardia-browser/t3/audit-mac-performance-regressions | no | unreviewed |
| commit 88443ff6b | ? | Merge pull request #4295 from ardia-browser/fix-3469-ranged-site-choices | no | unreviewed |
| commit 243dec017 | ? | Profile switcher: drop the roomier icon cells | no | unreviewed |
| commit 70a54b0d5 | ? | Bench: interleaved macOS React Native vs WebUI shootout and parity gate (#4308) | no | unreviewed |
| commit c7ae871c4 | ? | WebUI: compositor PeekStage motion and shared PopoverBubble host contract (#4303) | no | unreviewed |
| commit 0eaeff3e8 | ? | Desktop WebUI: share one renderer process across regular chrome://ardia/ shell windows (#4296) | no | unreviewed |
| commit bbeff8c24 | ? | Imports: merge bookmarks only once the profile's tree is read from Chrome, and claim a pre-fix folder only when adding to it | no | unreviewed |
| commit 8a96b5e7d | ? | Auto PiP: tab dialogs keep the 400 ms hold, and a call that starts during it still waits for its page | no | unreviewed |
| commit 45c3a8e13 | ? | Imports: record every folder an import makes, let pre-fix folders match on evidence, and budget all shared pages | no | unreviewed |
| commit 7cb082929 | ? | History sync: a reload that replays buffered changes schedules the quiet-time index | no | unreviewed |
| commit 1ea49378f | ? | macOS: dev-only WebUI shell flag (ARDIA_SHELL=webui) and apps/desktop --mode mac target (#4307) | no | unreviewed |
| commit 890d1c37e | ? | History index: no index for an empty batch, positions by binary search, built once batches go quiet | no | unreviewed |
| commit 902511d69 | ? | Imports: repeat bookmark imports reuse only folders their own source made, pair same-named folders as a whole, and read padded ports | no | unreviewed |
| commit 80d8b9d6b | ? | Liveness review fixes: a lock, a relay and the train pid are trusted only when they're really ours | no | unreviewed |
| commit 7b884a334 | ? | Signal-0 liveness checks count EPERM as alive, so a sandbox doesn't read live processes as gone | no | unreviewed |
| commit b0801b25c | ? | Engine: a Mac window's compositor goes without waiting on the GPU process | no | unreviewed |
| commit 255187102 | ? | Imports: a repeat import adds only the bookmarks the profile lacks, and Arc profiles keep their pins | no | unreviewed |
| commit 99f250ca9 | ? | Desktop engine: shared compositor-locked layout drag and Viz surface sync coordinator (#4293) | no | unreviewed |
| commit 58e41b396 | ? | Desktop engine: shared gesture router and spring pager engine (#4289) | no | unreviewed |
| commit 617f872f2 | ? | Desktop engine: shared optimistic tab switch and reveal coordinator (#4290) | no | unreviewed |
| commit b423fb9fe | ? | WebUI: a New Tab never lingers over the incoming page on a tab or profile switch (#4286) | no | unreviewed |
| commit de8bc6546 | ? | Nightly 0.2.49-nightly.1: notes cover what shipped, and nightlies lose the 1-3 bullet cap | no | unreviewed |
| commit 7fafb1a56 | ? | AGENTS.md: say at once when an instruction caused what the owner asks to change | no | unreviewed |
| commit c9e6e183c | ? | Light mode: a readable caret and inline completion in every field, and stronger quiet bar glyphs (#4192) | no | skipped-needs-probe (from results/patches_rows.md) |
| commit 1522856c9 | ? | Pages keep hover and clicks under faded-out views; hover loss lasting until quit is reported (#4191) | no | skipped-needs-probe (from results/patches_rows.md) |
| commit 929ff8403 | ? | Peek: the card's top-bar buttons take a press while the card is pinched (#4190) | no | skipped-needs-probe (from results/patches_rows.md) |
| commit cf00130b6 | ? | Minimalism mode: letters stay the default; site logos and custom letters are choices (#4197) | no | unreviewed |
| commit 473eeff7a | ? | Android: iPhone-parity tab switching, floating page menu and Material You Settings (#4244) | no | unreviewed |
| commit 2c19cea1b | ? | Telemetry: close the non-Windows gaps from the problem report (#4203) | no | unreviewed |
| commit de696f1e7 | ? | Settings: Back and Forward return to where each page was scrolled (#2713) | no | unreviewed |
| commit 96e1861c7 | ? | Onboarding: eliminate web/desktop compositor flicker and scroll snap-back judder (#4231) | no | unreviewed |
| commit 002d487df | ? | Engines: a tab a page opened onto a streaming site moves to WebKit (#2158) (#4178) | no | unreviewed |
| commit 691fc334b | ? | Clear: a second click closes the tab it kept, as in Arc (#4194) | no | unreviewed |
| commit 0510ab4b2 | ? | Split View: Esc on a new empty pane closes it (#4188) | no | skipped-needs-probe (from results/patches_rows.md) |
| commit 2ea13b577 | ? | Merge pull request #4195 from ardia-browser/fix/find-cmd-w-closes-tab | no | unreviewed |
| commit db4bbc70f | ? | Merge pull request #4224 from luangjokaj/fix/pip-reopens-in-video-shape | no | unreviewed |
| commit b7aa39dfb | ? | Picture in Picture: review fixes for the forgotten PiP size | no | unreviewed |
| commit f745845e3 | ? | Windows WebUI: Ardia.Browser AppUserModelID and a working maximize button (#4208) | no | unreviewed |
| commit d9971c20c | ? | ardia command: count the engine stopping control itself and re-approvals that restore it (#4212) | no | unreviewed |
| commit a7233176a | ? | Merge remote-tracking branch 'origin/main' into fix/find-cmd-w-closes-tab | no | unreviewed |
| commit dc31f6b60 | ? | Tabs: always-on console and network diagnostics, and trusted input without a debugger (#4204) | no | unreviewed |
| commit 5680f3246 | ? | Merge pull request #4214 from ardia-browser/fix/profile-field-loading | no | unreviewed |
| commit 3070ddf01 | ? | Merge branch 'main' into fix/profile-field-loading | no | unreviewed |
| commit 9ed6e359d | ? | Downloads button: its own right-click menu with Clear Downloads (#4196) | no | unreviewed |
| commit e8adc8399 | ? | Live folders: the warning sign sits at the header's far right (#4198) | no | unreviewed |
| commit 611122cf4 | ? | Main-thread freezes from 0.2.48: engine reply scans, file opens, WebKit cookie scans, intro music; name system freeze frames (#4189) | no | unreviewed |
| commit 100c63fab | ? | Plugins: official copies move into place before they're sealed; symlinked ~/.local/bin works (#4170) | no | unreviewed |
| commit 225c90f21 | ? | Merge pull request #4074 from ardia-browser/fix/continuous-corners | no | unreviewed |
| commit 3b059f9bb | ? | Merge pull request #4075 from ardia-browser/fix/sidebar-url-geometry | no | unreviewed |
| commit 33448e5c2 | ? | Peek: ⌘W closes the Peek even while its Find bar is open | no | unreviewed |
| commit a6d624138 | ? | Windows engine: default flagless launch to WebUI when ArdiaApp.dll is absent (#4162) | no | unreviewed |
| commit 8784fb838 | ? | Merge pull request #4157 from luangjokaj/fix/onboarding-scroll-and-alignment | no | unreviewed |
| commit b384e45b4 | ? | Windows: pin engine windows-engine-20261124-2 (#4118 WebUI shell) and bring the WebUI pilot checks up to it (#4160) | no | unreviewed |
| commit 46140feef | ? | Windows WebUI: signed in-app updater (windows-update.json + ardia-update-verify) (#4151) | no | unreviewed |
| commit c44a2f300 | ? | Onboarding scroll: review fixes for tiny deltas and held swipes | no | unreviewed |
| commit 8aea687a4 | ? | Site: Sponsors under Contributors, with monthly donors listed automatically (#4131) | no | unreviewed |
| commit d1cdcd53c | ? | CI: right-size the slow Linux jobs and cache Android's Gradle builds (#4137) | no | unreviewed |
| commit c40cd3192 | ? | win: host the WebUI shell on Chromium's BrowserView with companion browsers and the remaining host calls (#4118) | no | unreviewed |
| commit 8b88317ae | ? | win: package, install, upgrade and tour the WebUI shell beside the React Native default (#4116) | no | unreviewed |
| commit 479e79f0c | ? | Onboarding: one scrolling column of questions beside a live preview, opened by a full-screen intro (#3567) | no | skipped-needs-probe (from results/patches_rows.md) |
| commit 2a3251058 | ? | Merge pull request #4117 from luangjokaj/fix/60-pip-closes-on-first-press | no | unreviewed |
| commit cb9ac11da | ? | Windows WebUI (5B-3a): take the platform-neutral Linux patches, UTF-16-safe paths, Windows crash dumps and report drafts (#4115) | no | unreviewed |
| commit b433191ec | ? | Windows WebUI host: desktop documents, generated routes, startup migration, asset containment, and HTMAXBUTTON state (#4088) | no | unreviewed |
| commit f8f1233ee | ? | Picture in Picture: review fixes for the PiP-only state and the gesture log | no | unreviewed |
| commit 6548c5cd6 | ? | Engine CLI: control-socket DevTools sessions, native snapshot, settle barrier, pre-click hit test and offscreen screenshots (#4063) | no | unreviewed |
| commit 0c303ebf7 | ? | Android: real Liquid Glass on every glass surface, the page bar over the live page included (#4053) | no | unreviewed |
| commit bdf59bd17 | ? | Control socket: spaces, tab groups, bookmark folders and silent file upload/download arms (#4062) | no | unreviewed |
| commit 322eb6975 | ? | Verify Windows update manifests with Ed25519 via ardia-update-core (#4065) | no | unreviewed |
| commit 108c6c3e7 | ? | iPhone: our Liquid Glass instead of Apple's, live over the page on every surface (#4054) | no | unreviewed |
| commit 58f5b0cc8 | ? | iPhone: owner-reported regressions: search margins, no bounce, menu icons, bar fold, round buttons, instant Settings titles (#4072) | no | unreviewed |
| commit 65406d12d | ? | Plugins v2: redacted state event subscriptions and validated state intents (#4060) | no | unreviewed |
| commit 77f36e577 | ? | Windows: restartable RNW-to-WebUI data migration with rollback proof (#4052) | no | unreviewed |
| commit d65d8070c | ? | Windows desktop host: Win delegate behind ac_desktop_platform.h, Mica and snap, Windows wording for --mode win (#4039) | no | unreviewed |
| commit 842f6e33c | ? | Linux: drop a closed tab's binding and viewports instead of keeping them until the window closes (#4051) | no | unreviewed |
| commit 81e924fd0 | ? | Command bar: each route of a hash-routed site (Roam #/app/…) is its own page (#2618) | no | unreviewed |
| commit 1e9adc44f | ? | Host API schema: module domains for shell, sync and import (#4035) | no | unreviewed |
| commit b27ff8234 | ? | plugin-broker: host tests build the sdk-bench bundle themselves, so confine_order passes on a fresh checkout (#3769) | no | unreviewed |
| commit 548b7471b | ? | Control socket: devtools.* for performance insights, Issues, source-mapped stacks, the CSS cascade and logpoints (#3994) | no | unreviewed |
| commit 207150ada | ? | Security policy: how to report a vulnerability privately, what's supported and in scope (#3668) | no | unreviewed |
| commit 2628b51ab | ? | Engine: extract engine/ardiacore-desktop with the ac_desktop_platform.h delegate (#4027) | no | unreviewed |
| commit 512779e92 | ? | Host API schema: module domains for positional Expo functions, piloted with shaders (#4002) | no | unreviewed |
| commit 7d32a099b | ? | Rust core: Netscape HTML bookmarks parser in ardia-import-core behind libardia_import (#4011) | no | unreviewed |
| commit 85a4b4f80 | ? | Picture in Picture: pinch and ⌘-scroll reach an unfocused PiP window without a click (#3979) | no | unreviewed |
| commit be30513cc | ? | Linux updater: verify update manifests with ardia-update-core (#4014) | no | unreviewed |
| commit d8f45d2a6 | ? | Linux sync: vault crypto, keys and the recovery phrase run on the Rust core (#3983) | no | unreviewed |
| commit f618c89ab | ? | Windows: pilot the shared desktop UI on Chromium WebUI behind --ardia-shell=webui (#3754) | no | unreviewed |
| commit 9bdf45951 | ? | Desktop UI: apps/linux becomes apps/desktop with --mode linux and --mode win (#3972) | no | unreviewed |
| commit 5115e8b5e | ? | Favicons: a private window reads other profiles' icon stores read-only (#3886) | no | unreviewed |
| commit d7d798d7b | ? | Host API schema: generate the custom-only engine domains (#3981) | no | unreviewed |
| commit 307b1a5d1 | ? | Engine key: read platform sets in series selectors and GN conditions, keeping every published Mac and Linux key (#3969) | no | unreviewed |
| commit fbcea68f2 | ? | Rust core: ardia-update-core verifies signed Linux update manifests, with a C ABI and shared vectors (#3968) | no | unreviewed |
| commit 312fdcb73 | ? | Host API schema: generate the remaining service-backed engine domains (#3966) | no | unreviewed |
| commit 23f146437 | ? | Android tab view: the Archive card comes back after a switch to Incognito and back (#3774) | no | unreviewed |
| commit f966e53b8 | ? | Android Glass: the collapsed host pill shows its site again (#3941) | no | unreviewed |
| commit 84f6d1b0a | ? | Fix Android Material You Settings, tabs, and search inconsistencies (#3615) | no | unreviewed |
| commit 7f58741c1 | ? | Android phone app: Material 3 Expressive dropdowns and AlertDialogs in Material mode (#3426) | no | unreviewed |
| commit 239fcaaef | ? | Android: real Liquid Glass, a lens and rim light ported from liquid-dom, with native Glass as the default (#3759) | no | unreviewed |
| commit c6cd31803 | ? | Cleanup: dead native Mac methods and dead script code, shared PNG and median helpers (#3925) | no | unreviewed |
| commit bd4fe6fcc | ? | build-app: Release builds target arm64 only, as the release archive does (#3924) | no | unreviewed |
| commit 7064a2257 | ? | Cleanup: remove dead exports, components and helpers across the shared UI, packages and Linux (#3921) | no | unreviewed |
| commit 787bd473e | ? | Control socket: control.devtoolsEndpoint hands the DevTools token only to programs the socket let in (#3908) | no | unreviewed |
| commit 3441cea0c | ? | Tabs: choose which tab comes forward after closing one (previously active, or the tab above) (#3884) | no | unreviewed |
| commit 2b7ca9638 | ? | Conventions: no comments, no bare sleeps and dated skips, checked across the repo (#3819) | no | unreviewed |
| commit caeaaa77b | ? | Control socket: trust a site in the built-in ad blocker (sites.allowAds, sites.blockAds, sites.adBlocker) (#3852) | no | unreviewed |
| commit ebf5eaa04 | ? | Session: a damaged session.json is kept aside and restored from a daily backup, never written over (#3821) | no | unreviewed |
| commit 51d905ec5 | ? | Copied and shared links can't skip tracker stripping (#3807) | no | unreviewed |
| commit 992be52bd | ? | Secrets stay branded in JS, and telemetry, logs, sync and the socket refuse them (#3833) | no | skipped-needs-probe (from results/ts_logic_packages.md) |
| commit 635ddbb8b | ? | CI: the PR bots spend a fraction of the shared GITHUB_TOKEN budget (#3882) | no | unreviewed |
| commit b3ab782f9 | ? | Privacy: audited list of every host Ardia contacts, test-enforced, and notification icons that never fetch from the web (#3811) | no | unreviewed |
| commit e6419d598 | ? | Plugins: a plugin that can reach the ardia command's full control says so first, on its consent sheet and in Settings › Plugins (#3847) | no | unreviewed |
| commit cd5125751 | ? | Mac app: stamp which engine it was built against and fail fast on a mismatched public interface (#3800) | no | unreviewed |
| commit 7e35288be | ? | Perf gate: the same verdict in about 45 minutes instead of 90-100 (#3770) | no | unreviewed |
| commit 4b1a3d091 | ? | Plugin sandbox denies by default; archive and import ZIP caps; plugin Swift tests on PRs (#3838) | no | unreviewed |
| commit bb040d850 | ? | Release: a one-second preflight that fails before the build (#3798) | no | unreviewed |
| commit bae0bc974 | ? | CI: lock the regression tests of closed bugs, and check the tests the parity doc cites (#3810) | no | unreviewed |
| commit b75e0f36b | ? | Engine patches: every patch says why it exists and when it can go, checked by a test (#3801) | no | unreviewed |
| commit ff9c626b2 | ? | Engine: watch Chromium and Helium upstream and lint that the pins agree (#3804) | no | unreviewed |
| commit f6abe0218 | ? | Windows CI: real input beside the launch checks, pnpm install retries, and a working first-run tour stop 06 (#3780) | no | unreviewed |
| commit fa92aaf4e | ? | Sync: a cycle with nothing new no longer walks each profile's whole history (#3760) | no | unreviewed |
| commit c64345805 | ? | Linux acceptance: wait 15 s for the DevTools socket and retry startup connects (#3772) | no | unreviewed |
| commit 9de9e365f | ? | Android: the bottom bar no longer opens and closes on its own at the bottom of a page (#3404) | no | unreviewed |
| commit 7e10e213d | ? | Engine key: hash the Windows engine's own build plan, keeping the Mac and Linux keys and their history unchanged (#3693) | no | unreviewed |
| commit 29eab9289 | ? | Tabs: projecting the store onto Chrome's strips costs the strip's tabs, not tabs × groups × members (#3753) | no | unreviewed |
| commit 17c57c4a1 | ? | Sync: the Mac and iPhone apps use the Rust core for vault crypto and the recovery phrase (#3733) | no | unreviewed |
| commit 0edeca085 | ? | CI: split browser tests from 3 to 6 shards, synced with Boat overflow (#3766) | no | unreviewed |
| commit 1bd0e874e | ? | Hover: the highlight follows a moving pointer while a list scrolls, and never lands on a part the list hides (#3510) | no | skipped-needs-probe (from results/patches_rows.md) |
| commit a31578ac5 | ? | CI: move long Checks, Linux and Android jobs to Boat when GitHub runners are busy (#3749) | no | unreviewed |
| commit d2fc2748f | ? | Command bar: late search suggestions add rows below instead of replacing them (#3700) | no | unreviewed |
| commit 32869801a | ? | Rust core: build the sync core inside Chromium's Linux build with BoringSSL and pass the shared vectors (#3702) | no | unreviewed |
| commit 1a9c1373e | ? | Host API schema: generate the bookmarks and favicons domains (#3708) | no | unreviewed |
| commit 23fb54552 | ? | Rust core: sync vault format and recovery phrase in packages/core-rs, proven against the shared vectors (#3692) | no | unreviewed |
| commit 764dedd64 | ? | Window drag: macOS moves the window again on 27.2+, so tiling, snapping and Spaces work (#3695) | no | unreviewed |
| commit 78dce03bc | ? | Command bar: the inline completion no longer blinks off and on with every keystroke (#3699) | no | unreviewed |
| commit 1a69d6865 | ? | Groups: one tab's title update no longer re-splits every title and re-parses every host (#3711) | no | unreviewed |
| commit 6a605f64b | ? | Merge pull request #3717 from luangjokaj/icon/dev-icon | no | unreviewed |
| commit 4714aaaae | ? | Dev icon: the tile stays green in dark mode | no | unreviewed |
| commit d5e8c168f | ? | Dev icon: Debug builds wear the new mark | no | unreviewed |
| commit 61a3e48db | ? | Mac: a press that brings Ardia forward reaches AppKit, so hover and the caret don't die (halfActive) (#2839) | no | unreviewed |
| commit fe5ba6cba | ? | The ardia command fully controls the browser, and the engine stops deleting tabs under live CLI sessions (#3674) | no | unreviewed |
| commit 277bf39f2 | ? | Launch telemetry: cold_nth and version_age, so a two-day-old version stops reading 50% slower (#3650) (#3675) | no | unreviewed |
| commit 653edcaf6 | ? | Mac: a hidden WebKit tab no longer blanks every tab opened before it (#3646) | no | unreviewed |
| commit 65234fa4b | ? | Command bar: ⌘Z after the bar closed no longer crashes (0.2.47) (#3673) | no | skipped-needs-probe (from results/patches_rows.md) |
| commit c54eb6cb8 | ? | Windows: helper-process crashes are reported, from Crashpad's minidumps (#2442) | no | unreviewed |
| commit 80384b50c | ? | Windows: report where an unhandled rejection comes from, and fix the one it found (#2522) (#2524) | no | unreviewed |
| commit d3b8f8ff9 | ? | Report a Problem: Windows reports send, and Try Again starts over when the files changed (#3670) | no | unreviewed |
| commit f57a7d732 | ? | main CI: engine-key ignores Python bytecode, one repo name, fresh meadow posters, test_cast reads copies.tsv (#3651) | no | unreviewed |
| commit fccf1eb67 | ? | Linux: clip overflowing page viewports to the card instead of resizing per frame (#3640) | no | unreviewed |
| commit cf35eb80c | ? | Sidebar peek: slide in without overshooting or pulling back (#3636) | no | unreviewed |
| commit c0857bf62 | ? | Engine: Helium 0.22.2 (canvas noise fixes) on Chromium 158.0.8127.36 (#3595) | no | unreviewed |
| commit b7687c252 | ? | Linux: Turn On asks where the Sync folder goes, and Settings can move it while Sync is on (#2932) | no | unreviewed |
| commit de881e3e6 | ? | CI: run only the checks affected by each change (#3618) | no | unreviewed |
| commit b252140be | ? | Toolchain: typecheck with tsrs, move to pnpm 12.21.0 and turbo 2.11.13 (#3619) | no | unreviewed |
| commit 98ea17b16 | ? | Phones: the tab switcher answers on the next frame and takes taps as it lands (#3481) | no | unreviewed |
| commit 6105e53c8 | ? | Agent rules allow worktrees; quiet outside PRs go stale and close (#3599) | no | unreviewed |
| commit 82eee2748 | ? | CI: un-starve ubuntu-latest, stop cache thrash, compile the Mac app on PRs (#3589) | no | unreviewed |
| commit 27968a083 | ? | Build: the app compiles with Xcode 26 again (#2551) | no | unreviewed |
| commit c3c195305 | ? | Linux: every browser window starts the reader service, so Reader Text restyles an open reader (#3588) (#3598) | no | unreviewed |
| commit 7c641562c | ? | Tests: boundary table and hostile inputs checked at every privileged sink (#3571) | no | unreviewed |
| commit a630c15f2 | ? | iPhone UI consistency: shared pieces, states, wording and accessibility across every screen (#3526) | no | unreviewed |
| commit 005050812 | ? | Pages: the element pick check is part of the page protocol, so the Mac app builds again (#3537) | no | unreviewed |
| commit 32909de64 | ? | Android: Incognito says to update the WebView instead of leaving blank, dead pages (#3497) | no | unreviewed |
| commit 4c3e12527 | ? | Android: presses in the page menu, Settings and the deck bar work after they slide (#3498) | no | unreviewed |
| commit d9f6e7bfd | ? | Nightly 0.2.48-nightly.1 | no | unreviewed |
| commit c9cfb25a4 | ? | Content blocker: clean up saved filter lines Hide Element could not have written (#3500) | no | unreviewed |
| commit 7feacb7d8 | ? | Content blocker: clean up saved filter lines Hide Element could not have written (#3500) | no | unreviewed |
| commit b26745583 | ? | Android: R8 keeps ML Kit's component registrars, so Gemini Nano can start in release builds | no | unreviewed |
| commit f38cef3b0 | ? | Plugin toolbar badges round long counts instead of cutting them (#3320) | no | unreviewed |
| commit 05364477b | ? | Linux CI: the tiling-desktop list check reads the shell's array, not the `]` in `string[]` (#3488) | no | unreviewed |
| commit 90a6b6e5d | ? | Linux: page corners follow their pane, so no colour shows behind them (#3479) | no | unreviewed |
| commit 05d38bad1 | ? | Linux: window buttons follow the desktop's button layout (#3430) | no | unreviewed |
| commit e0351f2a9 | ? | Linux: windows follow the native window shape, and Ardia's interface is clipped to it (#3470) | no | unreviewed |
| commit 2018bf8c8 | ? | Android: the theme art seed is a UInt literal, so Kotlin compiles the native module again | no | unreviewed |
| commit 9db6bb18d | ? | Picture in Picture: flicks, the tuck, and a pinch after the video changes shape | no | unreviewed |
| commit 4561a2f7f | ? | Merge pull request #3413 from ardia-browser/t3/fix-android-tab-switching | no | unreviewed |
| commit 42d48db1e | ? | Merge main into t3/fix-android-tab-switching | no | unreviewed |
| commit 00473f70b | ? | Merge main into t3/fix-android-tab-switching | no | unreviewed |
| commit c0e7f92d4 | ? | Merge main into t3/fix-android-tab-switching | no | unreviewed |
| commit 976b76712 | ? | Merge main into t3/fix-android-tab-switching | no | unreviewed |
| commit 80d8e911b | ? | Android: finger presses on the search panel's Incognito eyes and rows work again | no | unreviewed |
| commit b76408a8b | ? | Merge main into t3/fix-android-tab-switching | no | unreviewed |
| commit 0f0f8242f | ? | Merge main into t3/fix-android-tab-switching | no | unreviewed |
| commit e604bfb81 | ? | Android Night Shade: shade a known light site before its first paint | no | unreviewed |
| commit 141790aba | ? | feat(engines): carry a site's sign-in between Chromium and WebKit (#2942) | no | unreviewed |
| commit 0a8d087f7 | ? | Android: sync reads browser.db through expo-sqlite's engine, and a check keeps one engine | no | unreviewed |
| commit 53df2dd82 | ? | feat(webkit): WebKit pages at parity with Chromium for passwords, notifications, blocking, certificates and page tools (#2941) | no | unreviewed |
| commit 75495483d | ? | Engines: YouTube TV opens in WebKit from the first visit (#2553) | no | unreviewed |
| commit 9838bf87a | ? | Official plugins: fetched on Install, trusted by the pin; 0.2.47 installs keep working (#3373) | no | unreviewed |
| commit f45cdd89f | ? | Engine 0.2.48: iCloud Passwords reaches Apple's helper in an entitled build, Secure Input released on window blur, WebKit replica calls (#3368) | no | unreviewed |
| commit ae5965979 | ? | Pin the Command Line plugin at 0.6.0 (#3399) | no | unreviewed |
| commit babb32aa8 | ? | Canal+: open canalplus.com and mycanal.fr in WebKit and record their DRM faults (data only) (#2681) | no | unreviewed |
| commit 557b2f1b9 | ? | iPhone: Ardia signs with the default browser entitlement | no | unreviewed |
| commit 6be519b47 | ? | Picture in Picture: a window parked past the screen edge resizes where it is | no | unreviewed |
| commit baa0f23ba | ? | Little Ardia: links a page opens with a scripted click stay in the little window (#3233) | no | unreviewed |
| commit c311afd26 | ? | Merge main into pip-pinch-while-inactive | no | unreviewed |
| commit c9aed73dd | ? | Picture in Picture: only a press on the video activates Ardia, and review fixes | no | unreviewed |
| commit 0444ebd87 | ? | Perf runs read a calendar fixture; the menu skips re-syncs for changes it can't show (#3334) | no | unreviewed |
| commit aa70e46ec | ? | Picture in Picture: activation for a pinch keeps a full-screen source open, and its report survives a close | no | unreviewed |
| commit 89c839bac | ? | iPhone: SF Symbols, smooth rounded shapes, and Arc-style menu, search, switcher, start page and archive (#3118) | no | unreviewed |
| commit 1efe8e7c7 | ? | Settings: pick what ⌃Tab does, the address bar, ⌘L and toolbar-on-scroll with picture cards (#3303) | no | unreviewed |
| commit 58c4cead7 | ? | Passwords: Apple Passwords and the system password manager come back as 0.2.47 shipped them (#3308) | no | unreviewed |
| commit 6cc7ce190 | ? | CI: split the slow paths across runners and keep build caches (#3029) | no | unreviewed |
| commit 85f6a3b24 | ? | Bookmarks: the legacy bookmarks.json migration waits for Chrome's bookmark model before it applies (#3294) | no | unreviewed |
| commit 406e0ab9f | ? | Plugins on Linux: QuickJS plugin host and sandbox (groundwork) (#3260) | no | unreviewed |
| commit 7e3a0814f | ? | Agent brief: the control switch can't be judged with a debugging port | no | unreviewed |
| commit a067e3ba4 | ? | Tabs on top: a group opens and closes in one move, decided once (#3258) | no | unreviewed |
| commit 707e7f34e | ? | Perf: plugin chrome and the password migration cost nothing without plugin UI (#3270) | no | unreviewed |
| commit 98699ed23 | ? | Merge pull request #2844 from skap3214/fix/pip-stash-handle-click | no | unreviewed |
| commit 8ba99988e | ? | Store simulator: seeded random action sequences against the real browser store, with correctness rules and shrinking (#3250) | no | unreviewed |
| commit 11263d162 | ? | Merge pull request #2903 from ardia-browser/windows/typed-page-view | no | unreviewed |
| commit f7a808517 | ? | App icon: the Dock keeps the picked icon after a download (#3200) | no | unreviewed |
| commit 302aa325d | ? | Engine badge: the ink centring has regression tests | no | unreviewed |
| commit 387a06b37 | ? | Pin backup: the session write that drops pins waits for the backup on disk; a reopened pin copy keeps its history (#3197) | no | unreviewed |
| commit 9b2567ea4 | ? | Windows: the page view is typed against the shared WebView's native contract | no | unreviewed |
| commit 4b353929b | ? | Telemetry: count the favicons pages announce and how many came back empty | no | unreviewed |
| commit 45964a6e1 | ? | Toolbar: the address field's loading glow is one native view (#3169) | no | unreviewed |
| commit a781baa72 | ? | Tabs on top: match the auto-hide toolbar to the selected tab (#2092) | no | unreviewed |
| commit d83f625cc | ? | Telemetry: nothing is counted while sharing is off, and nothing counted then is ever recorded or sent (#3164) | no | unreviewed |
| commit 156f85726 | ? | Settings: opening it at a place drops a search left from before (#2855) | no | unreviewed |
| commit f1f07177c | ? | Sync: another Mac's visits keep the title this Mac's history list has (#2944) | no | unreviewed |
| commit 85da62788 | ? | React Native macOS: frames follow the window's own screen at its rate (100 Hz on a 100 Hz external display) (#2970) | no | skipped-needs-probe (from results/patches_rows.md) |
| commit 91d16ceb2 | ? | Sidebar: the page's scroll edges sit in the views it already has (#3135) | no | unreviewed |
| commit 86d45924f | ? | Content blocker: the first call after a profile unloads loads it again instead of failing (#3115) | no | unreviewed |
| commit f273400b9 | ? | Perf bench: every journey's measured window opens settled, and the harness's own sleeps are left out of timer counts (#3126) | no | unreviewed |
| commit 7707f3d28 | ? | Agent tooling: a pointer lock, and test instances download into their own folder (#3110) | no | unreviewed |
| commit 2568e69bb | ? | Sidebar: titles in fallback scripts keep the bottom of their glyphs (#3091) | no | unreviewed |
| commit ea0e561a3 | ? | Hidden sidebar: the pointer crosses a shared screen edge freely, and coming straight back peeks (#2833) | no | unreviewed |
| commit 45a58ea18 | ? | Content blocker: forgetting an unloaded profile no longer crashes the app (#3076) | no | unreviewed |
| commit e66c788a9 | ? | Perf bench: only a proven own browser is stopped, and a template needs installed components and both uBO stores (#3072) | no | unreviewed |
| commit 3e0e2d380 | ? | Peek: trackpad and mouse wheel scroll the Peek's page again (#3012) | no | unreviewed |
| commit 4504fcb90 | ? | Perf bench: the process-tree test waits for the helper's exec, not 300 ms (#3050) | no | unreviewed |
| commit 25abf14ef | ? | Perf bench: every native-bench run starts from a warm uBlock Origin cache (#3022) | no | unreviewed |
| commit a8d4700bc | ? | Sidebar: tab titles keep their descenders at Large and Larger text (#2991) | no | unreviewed |
| commit 9a5cd62f1 | ? | Film: 0.2.47-nightly.8's fixes, before and after | no | unreviewed |
| commit d325e35b8 | ? | iPhone: the page no longer shakes sideways in landscape (#2891) | no | unreviewed |
| commit 5c5be0898 | ? | Windows tour: a failed required stop is recorded, not fatal, and -Required keeps its value (#2865) | no | unreviewed |
| commit 8af161ce9 | ? | Android phone app: a Material You switch in Settings (#2901) | no | unreviewed |
| commit a31d3fa0f | ? | Import: the default search engine comes over from Arc and other Chromium browsers (#1795) | no | unreviewed |
| commit 7aab1829a | ? | iPhone Duo: the page fills the screen again, with + and Tabs in the sensor strip (#2842) | no | unreviewed |
| commit 0614df279 | ? | Auto-hide sidebar: shown while no page is open, as in Arc (#1791) | no | unreviewed |
| commit 710e61402 | ? | Command bar: Show Tabs Across the Top / Show Tabs in Sidebar (#1864) | no | unreviewed |
| commit 682293d37 | ? | Import: a bookmark with an empty name keeps it empty (#2558) | no | unreviewed |
| commit a5270eb15 | ? | Control socket: answer prompts and native menus the way a person does (#2827) | no | unreviewed |
| commit 64a435a6d | ? | Sidebar: New Tab docks from one laid-out height, and hover lets go when the window moves (#2894) | no | unreviewed |
| commit 6e77413a1 | ? | Control socket: sync writes, extension install and settings, engine and URL settings, library events, window geometry (#2816) | no | unreviewed |
| commit cbe89b8e5 | ? | config.json: folderStyle's default is "profile", now that folders take the profile's colour | no | unreviewed |
| commit 6deb8a463 | ? | Press bounce: a tab being renamed keeps its draft, and Reduce Motion stills the card lift and check mark | no | unreviewed |
| commit 3ffa7b8ac | ? | Press bounce: a quick press keeps dipping for its 90 ms, and a pending release honours a switch to still | no | unreviewed |
| commit 785d069e3 | ? | Control socket: tile folders, page icons, live folders, setup codes, Air Traffic rules, and a read-only shared-folder list (#2815) | no | unreviewed |
| commit b9f964127 | ? | Control socket: full control of the profile, self-describing methods (#2811) | no | unreviewed |
| commit c19f97ac1 | ? | Sidebar: folders without a group color take the profile's color | no | unreviewed |
| commit e5332e0cd | ? | Official plugins: Apple Passwords 1.0.0 is pinned and built in (#2882) | no | unreviewed |
| commit 917068cff | ? | Android scanner: a pairing code the single QR reader misses gets a second look with the multi-code reader (#2795) | no | unreviewed |
| commit 06f5df2eb | ? | Tabs: titles centre their capitals on the row, as Dia's do | no | unreviewed |
| commit 9ad2349f3 | ? | Text: the optical lift applies only to text that has lowercase | no | skipped-needs-probe (from results/patches_rows.md) |
| commit 3218131e8 | ? | Android moves like the iPhone across the app | no | unreviewed |
| commit b2a689d0b | ? | Plugins: a password-manager contribution, and Apple Passwords on both engines (#2841) | no | unreviewed |
| commit ed5d28b02 | ? | Linux DevTools: switching back to a tab no longer leaves docked DevTools blank (#2846) | no | unreviewed |
| commit 26197c2e6 | ? | Prebuilt engine: 82944557afd4 for macOS arm64 | no | unreviewed |
| commit 6052665e7 | ? | Phones: Paste and Go on iPhone, and Voice Search and Incognito Tab tiles on Android (#2824) | no | unreviewed |
| commit 310b88e84 | ? | Little Ardia: the switch for keeping new-tab links inside it is back, on by default (#2834) | no | unreviewed |
| commit 9bb407ef3 | ? | GitHub live folders: a blocked listing is counted only under the consent it started with, and the Linux contract fixture answers the three searches | no | unreviewed |
| commit 3d8426e24 | ? | Tab strip: a refused strip command no longer blocks that strip, and is counted (#2825) | no | unreviewed |
| commit e32dc4d1f | ? | Linux: Little Ardia opens at no more than 80% of the work area too (#2784) | no | unreviewed |
| commit 2abe68bff | ? | Android: pinch in to summarize the open page | no | unreviewed |
| commit 30f64e2cd | ? | Little Ardia opens at no more than 80% of the display it lands on (#2784) | no | unreviewed |
| commit 0b86eb661 | ? | Tabs: the Peek mark drops its plate, and letter tiles sit on their center | no | unreviewed |
| commit b1714db9f | ? | GitHub live folders: an org's token policy no longer breaks the folder, and the listing is three light searches side by side | no | unreviewed |
| commit aaef76f8a | ? | iPhone: pinch in to summarize the open page | no | unreviewed |
| commit d2d07f95d | ? | Android: iPhone redesign, drawn menus, and Browse for Me (#2744) | no | unreviewed |
| commit be0ed385a | ? | Merge main into engine/helium-0.22.1 | no | unreviewed |
| commit 2eee3eb52 | ? | Sidebar: drag a tab to another profile (#2780) | no | unreviewed |
| commit 1628f4ec2 | ? | Picture in Picture: the pointer shows the resize arrows wherever a press resizes the window (#2793) | no | unreviewed |
| commit 8b10587fd | ? | Document local iPhone installs over USB debugging | no | unreviewed |
| commit df0413ef5 | ? | Peek: Genie open and close on a native stage, seamless Open as Tab (#2168) | no | unreviewed |
| commit 1879347af | ? | Linux: windows show Ardia's logo, not Helium's (#2751) | no | unreviewed |
| commit 4a0caaf8a | ? | Sidebar: a split by drop joins pinned rows and list tabs; review fixes | no | unreviewed |
| commit 5b876cd20 | ? | Before/after film for 0.2.47-nightly.7 | no | unreviewed |
| commit ac5507585 | ? | Engine 158: keep the Linux patches' descriptions; the frameless-windows test applies to 158's frame files | no | unreviewed |
| commit 75289e0ff | ? | Sidebar: Arc's drag and drop: a drop line, split by dropping on a row, a see-through ghost | no | unreviewed |
| commit e24540741 | ? | Merge pull request #2658 from ardia-browser/nathan/fix-split-view-arrow-navigation | no | unreviewed |
| commit 4a2a2ff3d | ? | Official plugins: a closed Settings window takes its install sheet with it; the pin tool's fixture names its own artifacts | no | unreviewed |
| commit 2a18a96ce | ? | Official plugins: fixes from the second review | no | unreviewed |
| commit a1e1762d9 | ? | The ardia command leaves this repo: Ardia pins, bundles and offers it as the official Command Line plugin | no | unreviewed |
| commit 77c511c86 | ? | Content blocker: uBlock Origin 1.76.4 | no | unreviewed |
| commit f257d079c | ? | Before/after film for 0.2.47-nightly.6 | no | unreviewed |
| commit 5d4b96a26 | ? | Merge pull request #2590 from ardia-browser/fix/sync-held-keys-loop | no | unreviewed |
| commit fea46b532 | ? | Peek: centre the side buttons' glyphs and line them up with the title row (#2684) | no | unreviewed |
| commit 95001b275 | ? | iPhone tabs handover: an overtaken card open leaves no opening behind, and a painted replacement is not counted late | no | unreviewed |
| commit 41cbbd1e7 | ? | Merge pull request #2588 from luangjokaj/fix/linux-settings-icons | no | unreviewed |
| commit 97025f646 | ? | Native API 79: the plugin host adds the ArdiaPlugins module | no | unreviewed |
| commit 365d36ca9 | ? | Dev harness: the Debug plugin seam can call the native start directly | no | unreviewed |
| commit 50fe3df12 | ? | Dev harness: the Debug plugin seam includes the helper's supervision | no | unreviewed |
| commit f31677fe8 | ? | Plugin requires: prerelease versions compare identifier by identifier | no | unreviewed |
| commit 6719d8d20 | ? | ardia plugins check and install refuse what the app refuses | no | unreviewed |
| commit 53202e37a | ? | Dev harness: the plugin seam exists only in Debug builds | no | unreviewed |
| commit 513b0ad1f | ? | Plugin host fixes from the diff review | no | unreviewed |
| commit 608fca79e | ? | iPhone: the handover after a pull keeps its own pull, its current picture and the live page | no | unreviewed |
| commit 64cb6cba3 | ? | Tab switch: a sidebar press shows the page natively, JS catches up | no | unreviewed |
| commit e39898cf0 | ? | pip-click-seek-test: the drag rows follow the 3 pt click slop | no | unreviewed |
| commit 9bbed6b3e | ? | Tab switch: the New Tab field no longer comes back over the page when Ardia is busy (#2502) | no | unreviewed |
| commit 674c1cbf0 | ? | Merge pull request #2605 from ardia-browser/phone-build16-feedback | no | unreviewed |
| commit cf96a732b | ? | Merge the MacBook thread's head into the new-tab panel's closing fix | no | unreviewed |
| commit 24a83e979 | ? | Linux: stop New Tab lingering over the selected page | no | unreviewed |
| commit 40229febb | ? | Merge pull request #2007 from maciekzygmunt/fix-sidebar-scroll-jank | no | unreviewed |
| commit 592beffcf | ? | Sidebar: a tab rename survives its row scrolling out of sight | no | skipped-needs-probe (from results/patches_rows.md) |
| commit 510187711 | ? | Merge pull request #2515 from ardia-browser/fix/occlusion-hold-bound | no | unreviewed |
| commit d7c261c77 | ? | Merge origin/main into fix/occlusion-hold-bound | no | unreviewed |
| commit 77449e595 | ? | iPhone: the owner's five fixes from build 16 start here | no | unreviewed |
| commit 558f74cab | ? | Merge pull request #2487 from ardia-browser/nathan/fix-wayland-toolbar-page-loss | no | unreviewed |
| commit 0231947b9 | ? | Merge origin/main into nathan/fix-wayland-toolbar-page-loss | no | unreviewed |
| commit 2c1f60129 | ? | Merge pull request #2580 from ardia-browser/fix/pip-cmd-tab-browser | no | unreviewed |
| commit a0f06cd35 | ? | Picture in Picture: Cmd+Tab returns to the browser window instead of the floating video | no | unreviewed |
| commit 0b1ab0415 | ? | Merge feat/freeze-count into feat/freeze-cause | no | unreviewed |
| commit 8305ab32f | ? | Merge pull request #2455 from ardia-browser/fix/consent-generation | no | unreviewed |
| commit c8535ec91 | ? | Merge remote-tracking branch 'origin/main' into fix/consent-generation | no | unreviewed |
| commit b614d8588 | ? | Merge the Mac mini's unpushed consent fixes (a8834f8e6, 756e24a07) | no | unreviewed |
| commit d0533c6c8 | ? | native-bench writes the whole ARDIA_SWITCHES value; freeze tests start the watch in setup | no | unreviewed |
| commit c02830af3 | ? | Merge remote-tracking branch 'origin/main' into fix/consent-generation | no | unreviewed |
| commit 1785d13d5 | ? | Little Ardia: a link from another app no longer flashes the main window first | no | unreviewed |
| commit 3543955c1 | ? | Merge remote-tracking branch 'origin/main' into fix/consent-generation | no | unreviewed |
| commit cd022a7b7 | ? | Linux live contract test asks for the SSO reply before the rate limits | no | unreviewed |
| commit 9e95cf89d | ? | Smoke: the first-page Back check reads canGoBack from tabLive | no | unreviewed |
| commit 3e5b3f8d3 | ? | Merge remote-tracking branch 'origin/main' into fix/consent-generation | no | unreviewed |
| commit 0e5180553 | ? | Merge origin/main into fix/consent-generation | no | unreviewed |
| commit e5fd37401 | ? | Store retention tests: the group memo and strip cleanup tests catch their regressions | no | unreviewed |
| commit a8834f8e6 | ? | Telemetry consent: fixes from the gpt-6.2-sol review of 07c126209 | no | unreviewed |
| commit 6600d1777 | ? | Freeze capture: arming can't lose a waking loop's watchdog, and the daily limit holds across the ring | no | unreviewed |
| commit 07c126209 | ? | Merge origin/main into fix/consent-generation | no | unreviewed |
| commit 3043ac26b | ? | Merge pull request #2501 from ardia-browser/fix/asc-read-retry | no | unreviewed |
| commit 3ae1cac98 | ? | Telemetry consent: fixes from the final Codex review of the core | no | unreviewed |
| commit 44f35313c | ? | Sidebar: a tab close or insert animates only the rows you can see | no | unreviewed |
| commit fef36e28e | ? | Telemetry consent: freeze the known sites the per-file tripwire can't see | no | unreviewed |
| commit 76e0c50cb | ? | Tabs: page live state lives beside the store, not in it | no | unreviewed |
| commit a6e497457 | ? | Freeze monitoring: sample the stuck thread to say what caused a freeze, and keep a local record | no | unreviewed |
| commit 96420941a | ? | Merge origin/main into fix/consent-generation | no | unreviewed |
| commit eb7e5483f | ? | Merge pull request #2185 from dotyigit/fix/weakmap-chain-gc-freeze | no | unreviewed |
| commit aa946b206 | ? | Merge main into t3/polish-micro-interactions | no | unreviewed |
| commit 7b6954647 | ? | Freeze monitoring: count main-thread and JS-thread stalls, GC time and page hangs | no | unreviewed |
| commit 9b8415f35 | ? | History: one list copy per visit batch, and sync's 15 s pass stops at 90 days | no | unreviewed |
| commit b6d75a972 | ? | Merge pull request #2526 from ardia-browser/fix/linux-wording-dia-favorites | no | unreviewed |
| commit 6e66f3000 | ? | Merge origin/main into fix/weakmap-chain-gc-freeze | no | unreviewed |
| commit 987923a12 | ? | Merge origin/main into fix/consent-generation | no | unreviewed |
| commit c6a8a5863 | ? | iPhone: Browse for Me on the Expo app | no | unreviewed |
| commit fd70c2864 | ? | Linux: count a page that stops drawing while its toolbar peeks | no | unreviewed |
| commit 2e073346a | ? | Sidebar titles tell accessibility clients when their text changes | no | unreviewed |
| commit 6ca1d6f3a | ? | Merge main into fix-sidebar-scroll-jank | no | unreviewed |
| commit a47c7a515 | ? | Sidebar scroll: a wheel notch no longer blinks the row highlight, and Switch Control reaches every row | no | skipped-needs-probe (from results/patches_rows.md) |
| commit 03448ca64 | ? | Freezes: favicon writes keep no chain, and a slow forced collection stops every later one | no | unreviewed |
| commit 6552b4ad2 | ? | Merge pull request #2450 from ardia-browser/fix/sync-removal-settles-once | no | unreviewed |
| commit 0f660c4ca | ? | Dia import keeps the sidebar: folders, nesting, favourites and spaces come from Dia's own tabs.db | no | unreviewed |
| commit ff565eb84 | ? | Merge bonzai/preload-pages into bonzai/pip-close-record | no | unreviewed |
| commit e04eae611 | ? | Merge bonzai/top-apps-sharing-telemetry into bonzai/preload-pages | no | unreviewed |
| commit 49d52bf55 | ? | Merge bonzai/tab-press-drop-reasons into bonzai/top-apps-sharing-telemetry | no | unreviewed |
| commit c3de9df1c | ? | Merge main into fix-sidebar-scroll-jank | no | unreviewed |
| commit 6b33a6fe0 | ? | Merge main into bonzai/tab-press-drop-reasons | no | unreviewed |
| commit 8daa73c36 | ? | Merge origin/main into fix/sync-removal-settles-once | no | unreviewed |
| commit a9add29a7 | ? | Merge pull request #2430 from ardia-browser/fix/passwords-list-pages | no | unreviewed |
| commit 81409e9a0 | ? | Merge main into fix/consent-generation | no | unreviewed |
| commit 32494fe90 | ? | Telemetry: one consent generation, and nothing from while sharing was off is sent later | no | unreviewed |
| commit 66b9a66b6 | ? | Sync: a removal saved as a list is fixed to its records before the cycle that deletes them | no | unreviewed |
| commit d4a8f4082 | ? | Press and hover feedback: the rest of the rows, tiles and buttons | no | unreviewed |
| commit c7bc25eea | ? | Sidebar: the profile name in the header hides while the profile dots show | no | unreviewed |
| commit 669d3362a | ? | Press and hover feedback: rows, tiles and buttons squish and bounce back, highlights fade out | no | unreviewed |
| commit 1a1cc7def | ? | Tabs: a tab that hasn't painted yet keeps the New Tab background | no | unreviewed |
| commit e3cc51892 | ? | Onboarding pin preview: three tiles a row, like the sidebar | no | unreviewed |
| commit 9e790dcf9 | ? | Merge pull request #2086 from HarshitRuwali/linux-followups | no | unreviewed |
| commit 0e36582b8 | ? | Merge bonzai/preload-pages into bonzai/pip-close-record | no | unreviewed |
| commit c43e5efa8 | ? | Merge bonzai/top-apps-sharing-telemetry into bonzai/preload-pages | no | unreviewed |
| commit 24302bc14 | ? | Merge bonzai/tab-press-drop-reasons into bonzai/top-apps-sharing-telemetry | no | unreviewed |
| commit 728434c7b | ? | Merge main into the Expo phone branch: the iPhone search fix is already how the Expo app behaves | no | unreviewed |
| commit 975741110 | ? | Merge bonzai/paste-refused-telemetry into bonzai/tab-press-drop-reasons | no | unreviewed |
| commit 7f004359e | ? | Merge pull request #2428 from ardia-browser/fix/ios-suggestions-keystroke-jitter | no | unreviewed |
| commit 0f8053d91 | ? | Paste telemetry: only pasteboard type names on a fixed list of well-known ones are sent | no | unreviewed |
| commit 78e1d1029 | ? | ardiacore test script: the paint probe test is compiled again, and a check keeps every C++ test's build and run together | no | unreviewed |
| commit a923ee383 | ? | Settings › Passwords: unlocking thousands of logins no longer freezes Ardia | no | unreviewed |
| commit f7ea7b482 | ? | Merge pull request #2414 from ardia-browser/fix/zoomed-corners | no | unreviewed |
| commit 534e8720b | ? | Merge pull request #2274 from ardia-browser/fixall/side-panel-per-tab | no | unreviewed |
| commit d88577b4d | ? | Merge pull request #2286 from ardia-browser/fixall/shift-click-frame-peek | no | unreviewed |
| commit a4a1ffdd3 | ? | Merge bonzai/paste-refused-telemetry into bonzai/tab-press-drop-reasons | no | unreviewed |
| commit f67d0b712 | ? | Focus handoff wiring test: find end(_:restoring:) by its prefix and check the order of what it does | no | unreviewed |
| commit f54b1bc84 | ? | Merge fixall/side-panel-per-tab into bonzai/web-notification-failure-record | no | unreviewed |
| commit c74227ff4 | ? | Merge fixall/shift-click-frame-peek into fixall/side-panel-per-tab | no | unreviewed |
| commit 09914372b | ? | Merge bonzai/window-drag-paced into fixall/shift-click-frame-peek | no | unreviewed |
| commit 2a5d09de4 | ? | Merge pull request #2271 from ardia-browser/fixall/little-ardia-shortcut-anywhere | no | unreviewed |
| commit da7f13770 | ? | Merge pull request #2398 from ardia-browser/fix/usage-counts-consent-boundary | no | unreviewed |
| commit 82820ac48 | ? | Top Apps telemetry: a copy that a synced sharing setting starts is from sync | no | unreviewed |
| commit 56d797b86 | ? | Merge pull request #2079 from ardia-browser/fix/windows-pop-up-button | no | unreviewed |
| commit a6e1069cd | ? | Windows link checks: real-input Peek retries only clicks that never reached the page, and the 50-round loops need half delivered | no | unreviewed |
| commit 711b7a490 | ? | Merge main into fixall/side-panel-per-tab | no | unreviewed |
| commit 7380a1c06 | ? | Merge main into fixall/shift-click-frame-peek | no | unreviewed |
| commit 27b9051fa | ? | Merge main into fixall/little-ardia-shortcut-anywhere | no | unreviewed |
| commit a0727b8e0 | ? | Merge main into fix/usage-counts-consent-boundary | no | unreviewed |
| commit d3366f156 | ? | Merge pull request #2388 from ardia-browser/fix/linux-after-settings-redesign | no | unreviewed |
| commit f505dece9 | ? | Merge main into fixall/shift-click-frame-peek | no | unreviewed |
| commit 3a1c5ef01 | ? | Merge main into fixall/side-panel-per-tab | no | unreviewed |
| commit 7922e198f | ? | Merge main into fixall/little-ardia-shortcut-anywhere | no | unreviewed |
| commit 30fde06ff | ? | Merge main into fixall/shift-click-frame-peek | no | unreviewed |
| commit df1763f1d | ? | Merge pull request #2273 from ardia-browser/fixall/sync-cycle-cost | no | unreviewed |
| commit e73f6a971 | ? | Windows: pin engine windows-engine-20261117-9 | no | unreviewed |
| commit b5f09ddc1 | ? | Windows: a Settings pop-up shows a single down chevron too | no | unreviewed |
| commit 5769572b3 | ? | Windows menus: commit the switcher after a missed modifier release | no | unreviewed |
| commit e20bb4525 | ? | Merge main into the Expo phone branch: the iPhone development build over a cable moves to the Expo release path | no | unreviewed |
| commit 61dd37f98 | ? | Windows link script: a sandboxed page's link world is tracked whatever DevTools calls its origin | no | unreviewed |
| commit 76aa7b5c1 | ? | Merge pull request #2062 from ardia-browser/fix/windows-quit-after-tabs-confirm | no | unreviewed |
| commit 716920ad4 | ? | Phones: a pinned tile keeps the tab it opened, so a page that moved on doesn't get a second copy | no | unreviewed |
| commit ed4616613 | ? | Pinned section header: sidebar menu on right-click, row spacing, its own counts module | no | unreviewed |
| commit 0f6d34802 | ? | Windows: pin engine windows-engine-20261117-7 | no | unreviewed |
| commit d84231585 | ? | feat(omnibox): copy a suggested page's full URL from the command bar | no | unreviewed |
| commit dcf48e1ad | ? | Windows link script checks: a taken Peek click is judged by its missing click event | no | unreviewed |
| commit 980f6a4a0 | ? | Merge pull request #2054 from ardia-browser/fix/windows-copy-link-apps-center | no | unreviewed |
| commit 8e4b390cf | ? | Merge pull request #2020 from ardia-browser/fix/history-removal-test-node26 | no | unreviewed |
| commit 8d5ecba18 | ? | Merge main into fixall/sync-cycle-cost | no | unreviewed |
| commit f199949f4 | ? | Merge main into fixall/shift-click-frame-peek | no | unreviewed |
| commit 4a6e99d2a | ? | Extensions: Add installs in a profile shown inside another profile's window (#2345) | no | unreviewed |
| commit d1e5d72e3 | ? | Windows: pin engine windows-engine-20261117-6 | no | unreviewed |
| commit 34b974851 | ? | Linux sidebar: tabs reorder in every space, not only the one the window opened in (#2343) | no | unreviewed |
| commit a4f17c0af | ? | Merge pull request #2247 from ardia-browser/fixall/sync-remove-profile | no | unreviewed |
| commit 55251d46c | ? | Top Apps telemetry: a cleared 0.2.44 merge marker isn't a merge this launch | no | unreviewed |
| commit f890c7060 | ? | Parity: the 英数 and かな fix in WebKit tabs, as seen in a built app | no | unreviewed |
| commit 8a07d45b4 | ? | Merge pull request #2330 from luangjokaj/sidebar-peek-wheel | no | unreviewed |
| commit 6a727d560 | ? | Merge the branch's latest (another merge of main and its focusHandoff test fix) into this takeover | no | unreviewed |
| commit 9678f449d | ? | Merge main into fixall/little-ardia-shortcut-anywhere | no | unreviewed |
| commit ff9343e34 | ? | Merge main into fixall/shift-click-frame-peek | no | unreviewed |
| commit 859345caa | ? | Merge origin/main into the Picture in Picture close record, with review fixes | no | unreviewed |
| commit 1f92ff8ba | ? | Preload pages: Mac only until Linux and Windows answer it, and counted | no | unreviewed |
| commit 86b712cd0 | ? | Merge origin/main into the popup protected-media counts, with review fixes | no | unreviewed |
| commit 24b013c0a | ? | WebKit tabs: count the 英数 and かな keys handed to the input source | no | unreviewed |
| commit 3b22ba991 | ? | Merge pull request #2322 from ardia-browser/fix/page-cursor-reset | no | unreviewed |
| commit df36d8c5e | ? | Merge pull request #1725 from Ontrei/fix/extension-pins-before-toolbar-model | no | unreviewed |
| commit 9326045e8 | ? | Merge pull request #2290 from ardia-browser/fix/enterprise-context-info | no | unreviewed |
| commit ca3dc90c0 | ? | Merge pull request #2269 from ardia-browser/fixall/tab-numbers-copy-selected | no | unreviewed |
| commit 0d24eca70 | ? | Sync: the phone's sync script exports buildView, so main's space order test runs against the bundle | no | unreviewed |
| commit 00625644f | ? | Merge pull request #2281 from ardia-browser/fixall/open-downloaded-archive | no | unreviewed |
| commit 1f0981bc6 | ? | Merge main into the Expo phone branch: sync's linear bookmark and history work (#2181), spaces in the Mac's sidebar order (#2264, its sync script change lands in packages/phone), Linux and Windows fixes | no | unreviewed |
| commit eb0658b69 | ? | Windows: pin engine windows-engine-20261117-3 | no | unreviewed |
| commit c547fe86d | ? | Merge main into fixall/sync-cycle-cost | no | unreviewed |
| commit d8d4c07b6 | ? | Merge main into fixall/sync-remove-profile | no | unreviewed |
| commit 818bd5c94 | ? | Merge main into fixall/side-panel-per-tab | no | unreviewed |
| commit e2ccf8b06 | ? | Merge main into fixall/shift-click-frame-peek | no | unreviewed |
| commit e377c8281 | ? | ardia browse: fixes from the Browser Use cloud bench runs | no | unreviewed |
| commit be3938940 | ? | ardia browse: a click closes a site popup in its way through the popup's own close button | no | unreviewed |
| commit 6c5ab4dec | ? | Merge pull request #2277 from ardia-browser/fixall/webkit-focus-on-show | no | unreviewed |
| commit 72441f423 | ? | Merge main into fixall/little-ardia-shortcut-anywhere | no | unreviewed |
| commit 6086b1b0e | ? | Merge main into bonzai/top-apps-sharing-telemetry | no | unreviewed |
| commit 91c3f16f9 | ? | Merge main into bonzai/linux-session-test-clock | no | unreviewed |
| commit 9771fc397 | ? | Parity: fix the date and the commit reference in the 英数 and かな note | no | unreviewed |
| commit fa6380285 | ? | Parity: note the 英数 and かな fix in WebKit tabs (#775) | no | unreviewed |
| commit 3bb1c4e72 | ? | Merge pull request #1600 from torztomasz/fix-divider-label-spacing | no | unreviewed |
| commit 526bcff94 | ? | ardia browse: a stuck tab fails fast, and clicks get past survey invites, open menus and fading consent layers | no | unreviewed |
| commit 4edf83e6a | ? | Merge main into fixall/side-panel-per-tab | no | unreviewed |
| commit 8702d8674 | ? | Merge main into fixall/tab-numbers-copy-selected | no | unreviewed |
| commit 07e0a7952 | ? | Merge main into fix/enterprise-context-info | no | unreviewed |
| commit b6184075c | ? | Merge main into fixall/sync-remove-profile | no | unreviewed |
| commit c2fdf982e | ? | Merge main into bonzai/launch-chromium-startup-marks | no | unreviewed |
| commit ec5bb504e | ? | Merge main into bonzai/link-tab-first-focus | no | unreviewed |
| commit 652b1c508 | ? | Merge main into bonzai/webkit-input-source-keys | no | unreviewed |
| commit 237af77b2 | ? | Merge main into bonzai/keep-compositor-on-occlusion | no | unreviewed |
| commit 4aa7e4453 | ? | Merge main into bonzai/web-notification-failure-record | no | unreviewed |
| commit 03a01cabc | ? | Merge main into bonzai/window-drag-paced | no | unreviewed |
| commit a8664a084 | ? | Merge main into fixall/sync-cycle-cost | no | unreviewed |
| commit d7230f164 | ? | Merge main into bonzai/tab-press-drop-reasons | no | unreviewed |
| commit dbc6f4b20 | ? | Paste telemetry: count edit keys a page hands back, accepted or refused, and the first one after a handback | no | unreviewed |
| commit d9de65818 | ? | Merge main into fixall/open-downloaded-archive | no | unreviewed |
| commit c9ae0c5c5 | ? | Merge pull request #2249 from ardia-browser/fixall/sidebar-full-screen-page-peek | no | unreviewed |
| commit 7d9082934 | ? | Merge main into fixall/side-panel-per-tab | no | unreviewed |
| commit c4c12057f | ? | Merge origin/main into bonzai/crash-symbols-webui-pages | no | unreviewed |
| commit b172c1aeb | ? | Merge main into fixall/shift-click-frame-peek | no | unreviewed |
| commit 716c9026e | ? | Profile switch timing: each switch gets only its own native report, and unobservable swaps send none | no | unreviewed |
| commit a2c7cd41c | ? | Merge telemetry file-size fix into Live and extension performance | no | unreviewed |
| commit e494c4681 | ? | Merge main into fixall/open-downloaded-archive | no | unreviewed |
| commit bd1d90060 | ? | Merge pull request #2270 from ardia-browser/fixall/pin-names-strip-hold-split-even | no | unreviewed |
| commit 6df8fb89f | ? | Merge main into fixall/side-panel-per-tab | no | unreviewed |
| commit 4cb118bae | ? | Merge pull request #2233 from ardia-browser/fixall/dia-import-all-profiles | no | unreviewed |
| commit f002b99a3 | ? | Merge pull request #2285 from ardia-browser/fixall/ctrl-tab-next-tab | no | unreviewed |
| commit d5d22bf64 | ? | Live folders: a pull request's status badge stays in its row (#2174) | no | unreviewed |
| commit 12eefa91f | ? | Merge main into fixall/side-panel-per-tab | no | unreviewed |
| commit 248b14fc2 | ? | Merge main into fixall/open-downloaded-archive | no | unreviewed |
| commit 0acd5eeda | ? | Merge pull request #2283 from ardia-browser/fixall/address-bar-offers-on-hover | no | unreviewed |
| commit 9675ddf0a | ? | Merge pull request #2282 from ardia-browser/fixall/command-bar-window-centre | no | unreviewed |
| commit 4e4cd079c | ? | Merge main into fixall/open-downloaded-archive | no | unreviewed |
| commit 5db2ad4fa | ? | Merge main into fixall/webkit-focus-on-show | no | unreviewed |
| commit 8652942a1 | ? | Merge main into fixall/side-panel-per-tab | no | unreviewed |
| commit d4894cf5e | ? | Windows link-script checks: every run logs its round counts | no | unreviewed |
| commit 6e268928f | ? | Merge pull request #2255 from ardia-browser/fixall/linux-unhandled-rejections | no | unreviewed |
| commit 2813181b1 | ? | Merge pull request #2254 from ardia-browser/fixall/settings-glowup-crash | no | unreviewed |
| commit d3f288644 | ? | Merge pull request #2289 from ardia-browser/fix/settings-glowup-engine | no | unreviewed |
| commit 0db952ccc | ? | Merge sync CI fixes into the Live and extension performance branch | no | unreviewed |
| commit c46b5e1cd | ? | Fix Linux telemetry wording and opaque-path test assertions | no | unreviewed |
| commit 479b5463d | ? | Merge main into fixall/sync-remove-profile | no | unreviewed |
| commit f44b56e1f | ? | Merge pull request #2264 from ardia-browser/fixall/ios-space-order | no | unreviewed |
| commit 3dec89480 | ? | Windows engine inputs: accept the context-info patch, which Windows needs too | no | unreviewed |
| commit d6255ba15 | ? | Merge pull request #2272 from ardia-browser/fixall/about-cmd-w | no | unreviewed |
| commit 7b7873c89 | ? | Merge main into fixall/shift-click-frame-peek | no | unreviewed |
| commit 837b189ba | ? | Merge main into fixall/side-panel-per-tab | no | unreviewed |
| commit 9989f8420 | ? | Web notification telemetry: counts wait for consent, native API 75, its own type files | no | unreviewed |
| commit 5cbf86220 | ? | Merge pull request #2252 from ardia-browser/fixall/playing-now-card | no | unreviewed |
| commit 9ea0efaa1 | ? | Merge main into fixall/shift-click-frame-peek | no | unreviewed |
| commit 68a67b7a4 | ? | Merge main into fixall/side-panel-per-tab | no | unreviewed |
| commit 73d034acf | ? | Sync: the touched-key tracking and the cycle timing live in their own files | no | unreviewed |
| commit 73b5d480a | ? | Merge pull request #2251 from ardia-browser/fixall/top-apps-tile-hover-badge | no | unreviewed |
| commit 63a9aeb4a | ? | Merge pull request #2250 from ardia-browser/fixall/sidebar-folder-icons | no | unreviewed |
| commit ed86ec1a0 | ? | Dev: the acted-out engine notification delegate gets its own file | no | unreviewed |
| commit 710566ce9 | ? | Content blocking: a tab a page opens onto a page uBlock Origin blocked opens behind it | no | unreviewed |
| commit cddb35beb | ? | Content blocking: a tab a page opens onto a page uBlock Origin blocked opens behind it | no | unreviewed |
| commit 6bdf06fc2 | ? | Merge main into the Expo phone branch: Translate's remembered language and one-time consent (#2259) in the shared engine, with its tests; the SwiftUI app's files it and #2261 changed stay deleted, their behaviour to be ported to the Expo app; Linux Cast and crash reports, Spotify in WebKit, sidebar and import fixes | no | unreviewed |
| commit c02200208 | ? | Linux password field: keep a composition on blur and refuse a password that didn't fit | no | unreviewed |
| commit 4a9a73309 | ? | Merge pull request #2261 from ardia-browser/fixall/ios-empty-deck-haptics | no | unreviewed |
| commit 4e5f54640 | ? | Merge pull request #2259 from ardia-browser/fixall/ios-translate-language | no | unreviewed |
| commit e45849a0d | ? | Merge main into fixall/sidebar-full-screen-page-peek | no | unreviewed |
| commit 5df840063 | ? | Merge main into fixall/side-panel-per-tab | no | unreviewed |
| commit d1e8413d5 | ? | Merge main into fixall/pin-names-strip-hold-split-even | no | unreviewed |
| commit 976a79eb9 | ? | Merge main into fix/extension-pins-before-toolbar-model; pins come from one list | no | unreviewed |
| commit 651f4b5e1 | ? | ⌘T: letters typed right after it reach the New Tab box even when the app is busy | no | unreviewed |
| commit b8f259919 | ? | Crash reports send the kind of JS fatal, not its text, and give Hermes's message to the abort it belongs to | no | unreviewed |
| commit 0051df7eb | ? | ardia browse: read --scroll waits at the bottom for a feed that loads its next batch | no | unreviewed |
| commit 24b67f90f | ? | Command bar: ⌘Z and ⇧⌘Z undo and redo your typing | no | unreviewed |
| commit 835eca9d5 | ? | Merge pull request #2230 from ardia-browser/fixall/spotify-webkit | no | unreviewed |
| commit 35ce1a46f | ? | Engine symbols: concurrent symbolication runs, every release searched, an exact backfill | no | unreviewed |
| commit a3e0f40e1 | ? | Merge pull request #2241 from ardia-browser/fix/vsr-extended-pixels | no | unreviewed |
| commit 8bffdcb89 | ? | Pages keep their hover and keyboard focus: the hover probe repairs what it finds | no | unreviewed |
| commit de5bf6f5c | ? | Crash reports name the JS error that stopped Ardia, from Hermes or React Native | no | unreviewed |
| commit 045768a3c | ? | Window drag: macOS's own drag before macOS 27.2, paced to the display after | no | unreviewed |
| commit 22ccdd3d9 | ? | Parity: a row for reopening Ardia on Windows right after closing (#2095, #2044) | no | unreviewed |
| commit 38acbcad3 | ? | Profile switch timing: merge main, without a native API bump | no | unreviewed |
| commit 673d73d6b | ? | Profile switch timing: merge main, without a native API bump | no | unreviewed |
| commit 32e614aff | ? | Launch timing: merge main, keep the launch source and AppKit marks, drop the derived chromium_took_ms | no | unreviewed |
| commit 34786e517 | ? | Sync: a cycle after opening or closing a tab costs a fraction of what it did with a large history | no | unreviewed |
| commit 4fca9b0da | ? | Page drag: the slide-back override lives in the engine delegate, verified on a Mac | no | unreviewed |
| commit 779a3cb94 | ? | Merge main into fixall/linux-unhandled-rejections | no | unreviewed |
| commit c74a7598b | ? | Measure Live-folder and extension toolbar work | no | unreviewed |
| commit d64cdfe62 | ? | Full screen pages: the window's edge slides the sidebar out over the page | no | unreviewed |
| commit 563de6fb0 | ? | Full screen pages: the window's edge slides the sidebar out over the page | no | unreviewed |
| commit 4c0671d3b | ? | Sidebar: rows keep their hover unless the command panel is really drawn over them | no | unreviewed |
| commit 347c70057 | ? | Engine crashes get names: each published engine carries its dSYMs | no | unreviewed |
| commit 9a2e99c76 | ? | Linux engine: the login-password dialog keeps the typed password in zeroed pages, not a Views Textfield | no | unreviewed |
| commit 011d9e20a | ? | Merge main | no | unreviewed |
| commit 329f3d2d7 | ? | Merge main | no | unreviewed |
| commit efc8f5dc0 | ? | Linux: each published engine keeps its symbols by build ID, and symbolize.py names crash frames | no | unreviewed |
| commit f6ab4c38d | ? | Merge main into the Expo phone branch: the Linux build, wording and engine registry fixes (#2225), and the Windows and sidebar work since | no | unreviewed |
| commit fc459bf46 | ? | Merge pull request #2225 from ardia-browser/fix/linux-checks-green | no | unreviewed |
| commit 677345b1c | ? | Linux: build with All Open Tabs sync and forward its profile switch | no | unreviewed |
| commit 28ed0f1f5 | ? | Sidebar: closing a tab no longer leaves a blank row in the list (#2187) | no | unreviewed |
| commit f986f41d6 | ? | Phones: a keystroke in the search tray draws each suggestion row once, not twice | no | unreviewed |
| commit 94c15526d | ? | Sync: Swift and Kotlin seal committed test vectors to the same bytes, replacing the same-Mac live cross-check | no | unreviewed |
| commit 7445e3b5a | ? | Merge main into the quit-warning fix | no | unreviewed |
| commit c2806057a | ? | Merge main into the quit-warning fix | no | unreviewed |
| commit e957afc17 | ? | Phones: build-sim-app rebuilds the native app over its cached build products with 6 GB free, and keeps 10 GB for a build from nothing | no | unreviewed |
| commit a347de9c6 | ? | CI: the iOS workflow builds the Expo iPhone app for the simulator, unsigned, on every change to the phone app or its native module | no | unreviewed |
| commit d2d318aa5 | ? | perf benches: a copy given a bundle runs that bundle, even with Metro up | no | unreviewed |
| commit ac481852f | ? | Tabs on top: the edge fade is one mask over the strip, not a fade per tab | no | unreviewed |
| commit 99c7a0b24 | ? | Phones: Back at the root of Android's app sends the task to the background on every version instead of finishing it | no | unreviewed |
| commit d26392113 | ? | ardia browse: tabs it opens on a plain browser keep their timers running, and a navigation ignores the old page's fetches | no | unreviewed |
| commit f46bdedb4 | ? | Phones: iPhone's search stage, the native half of PR #2010's search morph: the pill grows into the panel with the keyboard and the panel folds back into the pill | no | unreviewed |
| commit cbde08e94 | ? | tests: peek-edge-test checks the peek in a full-screen window | no | unreviewed |
| commit 46f1ea732 | ? | Phones: corex-test runs the native module's device tests on a phone on demand, or only compiles them | no | unreviewed |
| commit 4d49f6dae | ? | Phones: the upgrade import is tested against a store the real Compose app wrote, captured on the F4 | no | unreviewed |
| commit 3a5fd89e2 | ? | Phones: Android's page is obscured only as far as the bar reaches: the pill's height when it collapses, and nothing under full-screen video, Find or the search tray | no | unreviewed |
| commit faf3cf565 | ? | Docs: what an Android candidate shows that isn't a regression: no Library entry in the old design, Copy Link as Compose, and a spoken voice search that needs a person | no | unreviewed |
| commit 103f290ce | ? | Phones: Android's store build says nothing of a Mac, Back leaves from the deck as Compose's does, and its page menu prints | no | unreviewed |
| commit 177dfa936 | ? | Phones: Android's page view takes iPhone's obscured insets: the page stops at the bars and the bands under them take the page's tones | no | unreviewed |
| commit d1d98c831 | ? | Windows: pin engine windows-engine-20261116-7, autoplay round three | no | unreviewed |
| commit 9546e8e69 | ? | Android clean-up 5/5, follow-through: CI tests the Expo Android app, and the docs say where everything went | no | unreviewed |
| commit 6de2a532c | ? | Air Traffic Control: send links from other apps into a tab group (#381) | no | unreviewed |
| commit 683d4fecb | ? | Android clean-up 3/5, paths: the Expo Android build compiles the moved sources where they now live, and runs their tests | no | unreviewed |
| commit 0f7aadf43 | ? | Android clean-up 2/5, moves only: what the Expo app builds from apps/android moves beside it | no | unreviewed |
| commit a83ddfb2b | ? | Android clean-up 1/5, pins: the Compose references can be rebuilt from their commits, and the legacy store names are frozen | no | unreviewed |
| commit c896d9c38 | ? | Phones: the flagged one-container deck moves its container and cards in one frame, on one pixel grid, with the flag-off view tree | no | unreviewed |
| commit ca9200609 | ? | Phones: where the native build doesn't offer sync, as in Android's store builds, no sync entry is shown or opened and the sync runtime doesn't start | no | unreviewed |
| commit bbbbcb4d7 | ? | Snap keys: try two strategies side by side behind ARDIA_TEST snapKeys | no | unreviewed |
| commit 4755705fe | ? | Phones: an Android release workflow that builds, signs with the release key and attaches the APK to a draft prerelease | no | unreviewed |
| commit 75df1c937 | ? | Docs: what a first Android release still needs, as questions for the owner | no | unreviewed |
| commit d94eaf4c0 | ? | Phones: the upgrade reads main's library. defaults, so History entries hidden in main stay hidden | no | unreviewed |
| commit 1b15b1121 | ? | Phones: the Kotlin unit tests run on corex too (corex-test), and no Gradle runs on the Mac | no | unreviewed |
| commit 6188be873 | ? | Phones: in landscape the deck's bar clears the side navigation bar, the tray follows the keyboard after a turn, and sheets fit the window and stop at the side insets | no | unreviewed |
| commit 8eb8b433f | ? | Issues say who is working on them: /take, /drop, already-claimed and a 5-day expiry | no | unreviewed |
| commit 7528aab49 | ? | Phones: a render test pins Not Secure on a tab opened directly on an http address, and the deck's glass is seen over five opens | no | unreviewed |
| commit a672a802a | ? | Phones: Android builds can run on corex, from a pushed commit, with build-apk unchanged | no | unreviewed |
| commit bc8ff7865 | ? | Phones: iPhone's page states follow main: no port in the address, the loading placeholder centred, and a filled Try Again | no | unreviewed |
| commit 7ca14cdee | ? | Phones: the flagged Android card open hides the tapped card with its cover, unveils the page when the card stops, and ends square | no | unreviewed |
| commit 4e7c130ff | ? | Phones: iPhone's demo uses main's demo filter lists, so a fresh demo install shows the lists with their rule counts at once | no | unreviewed |
| commit 3fa565c4f | ? | Phones: iPhone's bottom bar collapses into main's host pill when you scroll down | no | unreviewed |
| commit e328f371e | ? | ardia browse: review fixes for the read waits and one-string script commands | no | unreviewed |
| commit 2b4392eff | ? | Windows self-check: a requested about:blank stays about:blank through a download | no | unreviewed |
| commit b63fc7d60 | ? | Windows: block autoplay per site and everywhere, as the Mac does | no | unreviewed |
| commit 23d031b17 | ? | Phones: iPhone's My Filters is main's MyFiltersEditor on the toolkit, and demo builds open any Settings page with -ArdiaSettingsPage | no | unreviewed |
| commit ad0d7b569 | ? | Windows: mount windows after the instance loads, and restore dropped letters only on proof | no | unreviewed |
| commit 0eba68736 | ? | Windows self-check: a hidden page's navigation in flight is listed as loading until its answer comes | no | unreviewed |
| commit 4dd6ac406 | ? | Windows: put back the letter the text field's stale first change erases, and mark New Tab page remounts | no | unreviewed |
| commit 39d38737f | ? | Windows engine: keep history past 90 days (keep-old-history), as the Mac does | no | unreviewed |
| commit 471c08438 | ? | Perf: sidebar-scroll-bench measures a flick and a wheel spin over the sidebar's tab list at 50 to 300 tabs | no | unreviewed |
| commit 41aa3db5f | ? | Profile pager: a swipe that stays on its profile makes no React commit | no | unreviewed |
| commit 710c7d5c4 | ? | Perf: swipe-bench measures the profile swipe over the sidebar and the top strip | no | unreviewed |
| commit 6fe172473 | ? | acperf postscroll: set the coarse delta first so it doesn't overwrite the point and fixed-point deltas | no | unreviewed |
| commit dde535b70 | ? | Merge main into the Windows copy fixes | no | unreviewed |
| commit f5107c320 | ? | Merge main into the Windows copy fixes | no | unreviewed |
| commit 093bd63fe | ? | Phones: iPhone's Spaces is main's SyncedSpacesView on Expo UI, in the system sheet | no | unreviewed |
| commit 5439cbc8e | ? | Release notes 0.2.47-nightly.3 and .4: list what the builds actually changed | no | unreviewed |
| commit 185bf60da | ? | Sync: a profile can sync all its open tabs, not just pinned ones | no | unreviewed |
| commit 1724543d1 | ? | iOS search and bar: untangle the morph code without changing a frame | no | unreviewed |
| commit d9b1164f8 | ? | Phones: render tests give appVersion() a fixed label, since its release label now comes from a native constant | no | unreviewed |
| commit ba36c8e42 | ? | Protected video: keep the native video under fixed headers like YouTube's | no | unreviewed |
| commit 19f2f55f8 | ? | Protected video: keep the display awake while playing, show Netflix's controls sooner, and fix review findings | no | unreviewed |
| commit 81bc4f012 | ? | Video upscaling tab-share check: bring the sharing tab back before measuring | no | unreviewed |
| commit 9aa0c9d21 | ? | Phones: MotionView's Android half runs a move's opacity, translation and scale on the RenderThread, so a stalled main thread can't freeze it | no | unreviewed |
| commit 3ced42942 | ? | iPhone search: clean up the pill/panel morph code without changing its motion | no | unreviewed |
| commit f933c6c4e | ? | Phones: a lab build can sample its JavaScript with Hermes' own profiler, and build-apk keeps the bundle's source map to name the frames | no | unreviewed |
| commit fc01b59f6 | ? | Protected video: smooth 4K on Netflix, real dropped frames, stats and thumbnails, and auto Picture in Picture that stays open, next episodes and restored tabs that play | no | unreviewed |
| commit c895233f5 | ? | Windows key hold: modifiers kept by side, no replay without a ready field, readiness only after the command, marked replays held in order | no | unreviewed |
| commit a987eb84b | ? | Phones: iPhone's Sync With Mac is main's page on Expo UI, with Connect to Your Mac drawn as the capsule main means | no | unreviewed |
| commit c879a0fb6 | ? | Background tabs tell their page the window they belong to from its first script | no | unreviewed |
| commit 21cba0e56 | ? | Merge main into the Windows copy fixes | no | unreviewed |
| commit 1bd3ca961 | ? | Linux engine: the renderer contract fixture stubs the idle watch RetireRenderer now drops | no | unreviewed |
| commit 15bf6790a | ? | Linux engine: GeoClue replies and signals belong to their session, and a reloaded shell drops its idle watch | no | unreviewed |
| commit 2d05a8823 | ? | Linux engine: a cached location keeps the time GeoClue reported it | no | unreviewed |
| commit b91f2a433 | ? | Linux engine: sites get their location from GeoClue | no | unreviewed |
| commit 6b4216662 | ? | Linux: system authentication falls back to the login password when polkit can't ask | no | unreviewed |
| commit 789df218c | ? | Linux: .deb and AppImage packages, and a launcher that decides the sandbox | no | unreviewed |
| commit c50e8997f | ? | Linux engine: the host fetches the release list and the kill switches | no | unreviewed |
| commit 78f414199 | ? | Linux: the shell resolves the shared .linux platform layer | no | unreviewed |
| commit e2de1f18f | ? | Phones: iPhone's Release build strips the debug map from React Native's prebuilt frameworks, keeping every function name | no | unreviewed |
| commit a958cb720 | ? | Tabs on top: tabs told apart without hovering, closable in place, gliding on a switch | no | unreviewed |
| commit 1a37578dd | ? | Paint probe: record why a window's pages look unpainted | no | unreviewed |
| commit d9d5bf3e3 | ? | iPhone search: the open-from-pill morph handles touches, grabs, text size and early closes | no | unreviewed |
| commit 485a2f59b | ? | Windows: Settings names Windows apps for links from other apps, and the command bar opens "In the center" | no | unreviewed |
| commit b86d885c0 | ? | Phones: iPhone's Appearance page is main's on Expo UI, seen beside it in the simulator | no | unreviewed |
| commit 2857572f8 | ? | Merge pull request #2022 from luangjokaj/fix/long-titles | no | unreviewed |
| commit a9735714e | ? | Phones: the system bars' icons are set natively and kept across activities, so light mode gets dark navigation buttons again on Expo 58 | no | unreviewed |
| commit 93cbb61f3 | ? | Release: every nightly and stable ships Windows installers and their engine's source, and refreshes the Windows update feed | no | unreviewed |
| commit a85338dbc | ? | Merge pull request #2018 from ardia-browser/fix/page-focus-on-load | no | unreviewed |
| commit 76f0c03ec | ? | Merge pull request #2030 from ardia-browser/fix/extension-badge-fit | no | unreviewed |
| commit 7a97ee92a | ? | Film fixes-page-focus: the key helper doesn't clash with the prelude's press | no | unreviewed |
| commit 8d3074a18 | ? | Merge origin/main into fix/page-focus-on-load | no | unreviewed |
| commit 346a48431 | ? | Phones: the iPhone half of the Settings pieces on Expo UI, drawn by main's own SwiftUI | no | unreviewed |
| commit 6df194284 | ? | Phones: Android's half of the Settings pieces on Expo UI, drawn by the Compose app's own settings composables | no | unreviewed |
| commit 394fb2f1b | ? | Extension badges fit four characters in every toolbar | no | unreviewed |
| commit 1bdf7f41c | ? | Merge origin/main into fix/page-focus-on-load | no | unreviewed |
| commit 82847d451 | ? | Page keeps the keyboard after the command bar closes or a tab switch (#1894) | no | unreviewed |
| commit 468170c05 | ? | Phones: the deck's opening callback is a worklet, so the deck opens on Expo 58 instead of crashing | no | unreviewed |
| commit 604effb3c | ? | Phones: containers whose touches switch off stay real views, so the switch never remounts what they hold | no | unreviewed |
| commit bc2fa1ea7 | ? | Pages opened from a New Tab take the keyboard as they load | no | unreviewed |
| commit 2d0bc5a07 | ? | Phones: Android's native half moves to Expo 58 and React Native 0.88, with the sync runtime on Hermes V1 and R8's optimize preset | no | unreviewed |
| commit 7dc955dc1 | ? | Phones: Expo 58 and React Native 0.88 for the phone, with its JavaScript brought up to them | no | unreviewed |
| commit 0e3db216b | ? | Merge main into the media card position fix | no | unreviewed |
| commit 9b8bbe681 | ? | Windows Memory Saver: fix what engine -14 showed | no | unreviewed |
| commit 29e3466da | ? | Merge pull request #2001 from ardia-browser/fix/atc-wildcard-patterns | no | unreviewed |
| commit 0e5937059 | ? | Merge main into the media card position fix | no | unreviewed |
| commit eb929a8ab | ? | Merge branch 'main' into fix/atc-wildcard-patterns | no | unreviewed |
| commit f98e2bbb1 | ? | Merge origin/main into sidebar-player-motion | no | unreviewed |
| commit 13dbeb5d9 | ? | History: the command bar searches the newest 5,000 pages, and launches report how old the oldest page is | no | unreviewed |
| commit 654d6396f | ? | Sidebar field: pinned extensions stay shown while one is being dragged | no | unreviewed |
| commit 755b35652 | ? | Merge main into the media card position fix | no | unreviewed |
| commit 6c19d12f4 | ? | Air Traffic Control: patterns without a scheme are wildcards | no | unreviewed |
| commit 1400982a3 | ? | Film fixes-extension-order: the sidebar address bar drag and Move to Front | no | unreviewed |
| commit 13430b8cb | ? | Windows Memory Saver: the engine keeps pages in use for every discard, not only the budget's | no | unreviewed |
| commit d2854fee5 | ? | Phones: iPhone's own context menus and action sheet behind the agreed menu API | no | unreviewed |
| commit ebd675b47 | ? | Merge pull request #1990 from ardia-browser/fix/narrow-window-sidebar | no | unreviewed |
| commit 154094b0b | ? | Docs: the iPhone speed comparison against the SwiftUI app, and what measuring on a real iPhone needs | no | unreviewed |
| commit 9feaf58ed | ? | Linux: Settings leaves out Open pop-up windows as tabs, and says pop-ups open as tabs | no | unreviewed |
| commit 7726cee84 | ? | Phones: the budget decides at any pacing, the fade's next scene is always drawn ahead, and the blend happens at the small picture's size | no | unreviewed |
| commit 43bef71a5 | ? | Phones: the lab's Telemetry section shows today's counts, native's pending counts and its consent | no | unreviewed |
| commit b97bb0fd0 | ? | Phones: the lab can read native's pending counts and usage consent without taking them | no | unreviewed |
| commit 3df44f141 | ? | Phones: the look's budget counts the scenes drawn on the worker, and the deck draws a scene every 400 ms and cross-fades between them, so the look costs about a third as much | no | unreviewed |
| commit 2f04b663d | ? | Merge pull request #1978 from ardia-browser/t3/watch-test-start-now | no | unreviewed |
| commit d355abc75 | ? | Phones: a lab can read today's usage counts, and the docs say how lab builds' telemetry is marked | no | unreviewed |
| commit 062bbd012 | ? | Phones: with Remove animations on Android, sheets come up and go at once, as Compose's do | no | unreviewed |
| commit dbd13030f | ? | Watch test: the 14-day watch starts now, not on a fixed date that has passed | no | unreviewed |
| commit 1d529448f | ? | Phones: the deck backdrop ignores redraws nobody can see, so a blinking hidden caret no longer stops the blobs for the rest of the process | no | unreviewed |
| commit 064176b61 | ? | ardia browse: fixes from review of the queue and eval timeout changes | no | unreviewed |
| commit 9f6113894 | ? | Windows engine inputs: a check that runs on every PR, without a Chromium tree | no | unreviewed |
| commit cccd6766c | ? | ardia browse: eval takes --timeout, and slow page code is named as the cause | no | unreviewed |
| commit be0dbd3b3 | ? | Phones: the Compose app's share target keeps its name after the upgrade, and a check proves the pair by name | no | unreviewed |
| commit 1e343bb81 | ? | Phones: phone-sync-mac checks that the Mac app matches the checkout before it launches, and the docs say no screen read while the phrase shows | no | unreviewed |
| commit 434149eb1 | ? | Phones and Compose: a widget change always lands, even within a minute of the last update, so a Color change and Stop Syncing reach the widgets | no | unreviewed |
| commit d9c8bdf79 | ? | Phones: Back reaches JavaScript again on Android 13 to 15, and after the app was once sent back on Android 16 | no | unreviewed |
| commit 3a2eb1367 | ? | Docs: tester steps 62 to 67 for sync20's review fixes, and what the Codex review of 15 November changed in the budget, page view and entry points sections | no | unreviewed |
| commit 07fca2a67 | ? | Phones: Android's permission dialog waits for its page to be on screen, asks one at a time, and survives activity recreation and a JS reload | no | unreviewed |
| commit 998f62979 | ? | Phones: the R8 name check matches Room's no-argument constructor as one method record | no | unreviewed |
| commit fb35ea88d | ? | Phones: a page's picture is published by generation: pinned in the image cache until its file lands, announced when it lands, and dropped with its page | no | unreviewed |
| commit 76e12959b | ? | Windows smoke: the hover check reads the page's events from the loopback server, not the window title (run on windows-engine-20261115-5, before the fix) | no | unreviewed |
| commit 27b4bf778 | ? | Phones: the budget counts all other main-thread work, so nothing of ours hides in the vsync wait, and the line prints the old whole-frame share beside the new one | no | unreviewed |
| commit e036e58a4 | ? | Windows smoke: a page's hover ends when the pointer leaves the window through the top band | no | unreviewed |
| commit 7f28c6768 | ? | Windows sync self-test: a password-bearing login wins over a passwordless duplicate, in either order (known answer, before the fix) | no | unreviewed |
| commit f7bf1b878 | ? | Merge pull request #1257 from narasaka/nathan/fix-paused-video-tab-switch | no | unreviewed |
| commit 6f7f1eeff | ? | Windows passwords: a passwordless login stays as it is, and a test pins the Mac's sealed-only case | no | unreviewed |
| commit 90aebd7a5 | ? | WebKit pages: a click on the sidebar over the page no longer clicks the page | no | unreviewed |
| commit 504a9db41 | ? | Phones: build-sim-app builds a Release iPhone simulator app from one commit's JavaScript, and rebuilds only the bundle when nothing native changed | no | unreviewed |
| commit f6e84607e | ? | Launch timing: record Chromium's startup, the AppKit launch marks and whether a login item or the user started the launch (#1952) | no | unreviewed |
| commit 35f46a55d | ? | Phones: the widgets take the Color setting, as Compose's do | no | unreviewed |
| commit 405cd8251 | ? | Phones: the snapshot lab line says how long the capture and the write took, and the bar thumbnail's lag is traced to the settle delay | no | unreviewed |
| commit 080cb4000 | ? | Phones: the tab pager rounds its cards to the display's own corner, as Compose's does | no | unreviewed |
| commit 9e3bc50f9 | ? | Phones: the system module gives the display's real corner radius, as Compose's pager reads it | no | unreviewed |
| commit 397f87ce4 | ? | Phones: pull to refresh settles on Compose's snappy spring in Compose's loading accent, and a page view takes the profile's surface behind a swipe | no | unreviewed |
| commit 5eab7188b | ? | Phones: a card grows with nothing mounting, the page takes over once it has painted, and the bars keep the tab's colours through the hand-over and across launches | no | unreviewed |
| commit 7250b4e60 | ? | Android: the Compose release build keeps Room databases' no-argument constructors, so WorkManager starts | no | unreviewed |
| commit ccf4e02da | ? | Phones: in the redesign the page runs full screen under the glass bar, with the bar's height as WebKit's obscured inset | no | unreviewed |
| commit 090d0d4ee | ? | Phones: the look budget judges the backdrop's duty cycle, the trace lists the look's views first, and the look counts what it draws | no | unreviewed |
| commit 86b1d53bc | ? | Phones: on iPhone the page view takes obscured insets, so a page can run under the redesigned bar with its fixed footer above it | no | unreviewed |
| commit 61809658d | ? | Toolbar: no hover fill on the other extensions while one is dragged; film fixes-extension-order | no | unreviewed |
| commit 00976dedc | ? | Phones: on iPhone the page bar sits 44 points above the screen's edge, as SwiftUI's does | no | unreviewed |
| commit 6656cc370 | ? | Linux host tests: the sidebar edge test builds under g++ 13, and the calendar bus tests run on a private session bus | no | unreviewed |
| commit 5ebe6fba7 | ? | Toolbar: reordering extensions moves real frames, so hover, z-order and the drop are right | no | unreviewed |
| commit be1948944 | ? | Film fixes-0247n3: downloads segment shows the panel opening and every click downloading | no | unreviewed |
| commit 92e0142b4 | ? | Windows self-check: wait for the restored page's own title after Back | no | unreviewed |
| commit 9a73c5b31 | ? | Videos: fixes-custom-lists, the before-and-after film for adding your own filter lists | no | unreviewed |
| commit 9ed14babd | ? | Windows doc: the ranked list drops the onboarding fixes and names the toolbar reorder that waits for an engine build | no | unreviewed |
| commit 5cc0ad14e | ? | Toolbar: drag a pinned extension to reorder the toolbar (#1935) | no | unreviewed |
| commit 299b02ab7 | ? | Downloads panel: a new download opens it again; a click outside still reaches the page (#1610) | no | unreviewed |
| commit f22ec1f2b | ? | Phones: the touch jar's source, its build script and the schedules for the current layout live in the repo | no | unreviewed |
| commit cd50cc670 | ? | Phones: the remaining list says the JavaScript group is empty and what phones have and haven't shown | no | unreviewed |
| commit 17240897f | ? | Merge the Windows branch (e212129ee: #1887, #1924) into #1812's fix | no | unreviewed |
| commit 337092ace | ? | Merge pull request #1931 from ardia-browser/fix/blank-pages-same-size-window | no | unreviewed |
| commit fcbf63f61 | ? | Pages no longer stay blank after a same-size window opens over their window | no | unreviewed |
| commit e212129ee | ? | Windows doc: the ranked list drops the two quit fixes and names what the walk and the testers found since | no | unreviewed |
| commit 33b5c13ac | ? | Phones: closing a card moves the deck in one frame on the UI thread, so the list and the card positions never disagree | no | unreviewed |
| commit 3903ee142 | ? | Merge the Windows branch (718026b37, with #1737 merged) into #1812's fix | no | unreviewed |
| commit 5aedfde85 | ? | Merge pull request #1884 from narasaka/fix/shortcut-recorder-arrow-keys | no | unreviewed |
| commit d93446415 | ? | Merge branch 'main' into fix/shortcut-recorder-arrow-keys | no | unreviewed |
| commit f431a7b00 | ? | Phones: the testers' fixed-clock run scripts and schedules live in the repo | no | unreviewed |
| commit 3c329a382 | ? | Docs: the iPhone list records the simulator re-check of the screens fixes, and nothing left to wire | no | unreviewed |
| commit 4fa9a15ed | ? | Windows pop-ups: a pop-up keeps Ardia running, and the last window's close is the one that quits | no | unreviewed |
| commit d29b3413f | ? | Linux: Your lists adds and removes filter lists by address through the bridge page, as on the Mac | no | unreviewed |
| commit 42dcbc270 | ? | Shortcuts: arrows, Home/End, Page keys and F-keys record as themselves | no | unreviewed |
| commit de86cd537 | ? | Linux: Hide Element's picker starts, because the host now runs the picker's pinned operations and the shell polls for the pick | no | unreviewed |
| commit dc7c8a286 | ? | Media card: follow a site's own position and correct ignored seeks, on top of main's loop fix | no | unreviewed |
| commit e0a83f5aa | ? | ardia browse flows: fail closed on secrets, writes, crafted files and site text | no | unreviewed |
| commit 6492a1f48 | ? | Settings › Privacy › Advanced: add your own uBlock Origin filter lists by address | no | unreviewed |
| commit ee6258ff5 | ? | Merge the Windows branch (1b43f22a2) into #1852's fix, and dock at moments that land inside the peek's close | no | unreviewed |
| commit c07144129 | ? | Engine test: the page host join fixture stubs the auto PiP departure calls | no | unreviewed |
| commit 7a442bd0d | ? | New Tab: an option to open an address of your choice instead of the New Tab page (continues #1640) (#1847) | no | unreviewed |
| commit 4fe00696e | ? | Phones: the connected-upgrade script checks the sync loop by itself and reads the double tab's whole chain | no | unreviewed |
| commit eafd071da | ? | Demo: a browser test for the animation, palette and stationary-pointer shim fixes (#1734) | no | unreviewed |
| commit d8033b9af | ? | Phones: a deck scroll animates only transforms and opacity, so it runs no layout pass | no | unreviewed |
| commit 33cef36b2 | ? | Phones: the sync helper never prints the phrase, types it through adb's stdin, and a file vanishing mid-listing no longer fails a pass | no | unreviewed |
| commit 38859f435 | ? | Phones: lab builds print one timing line per deck scroll, deck open, card open and tray open, with both threads' frames and the renders | no | unreviewed |
| commit f3189cbac | ? | Phones: a render test proves one Go through the Android build's field opens one tab and records one visit | no | unreviewed |
| commit 9cf076a80 | ? | Merge PR #1785's new Linux engine commits: hover over a page, unhandled Escape, app activation, small windows, report transport | no | unreviewed |
| commit 8b22cb333 | ? | Linux capture: list the advertised calls as string literals so the bootstrap capability parser reads them | no | unreviewed |
| commit bab451ece | ? | Merge main into peek-button-position | no | unreviewed |
| commit 9f81ad318 | ? | Phones: an opening card lands its picture where the live page starts, and the page cover's fade happens after the deck has gone | no | unreviewed |
| commit 4c0730e57 | ? | Phones: closing a tab from the deck no longer crashes; the poof's helpers are worklets, and the tests now run worklets the way the UI thread does | no | unreviewed |
| commit 4e21fc245 | ? | Merge main (d199b885c) into the Minimalism, Hide anything and Reading mode merge | no | unreviewed |
| commit f5469e950 | ? | CI: an Android pull request runs the emulator tests again, beside the build, on three emulators | no | unreviewed |
| commit d2e54a40f | ? | Phones: inline completion in the iPhone search field | no | unreviewed |
| commit d199b885c | ? | iPhone: motion follows Arc Search, measured frame by frame (#1829) | no | unreviewed |
| commit 985d4e47f | ? | CI: an Android pull request makes the release build again, in a job beside the debug one | no | unreviewed |
| commit ba655ed29 | ? | Merge pull request #1823 from ardia-browser/t3/windows-doc-fixed-items | no | unreviewed |
| commit d3d72959d | ? | Phones: the Mac sync helper splits into a Mac side on shiv and a relay where the phone is plugged in | no | unreviewed |
| commit 565792b67 | ? | Windows doc: #1709, #1748 and #1706 are fixed, and the address field's missing load takes their place in the list | no | unreviewed |
| commit e31e2a30b | ? | Merge main's Minimalism mode, Hide anything and Reading mode into the Windows branch | no | unreviewed |
| commit 1ae0c5dde | ? | Minimalism mode, Hide anything and Reading mode, after the Search browser (#1792) | no | unreviewed |
| commit 0e3986983 | ? | Linux auto PiP: Meet pops out when you leave its tab, and a leaving tab is told only once its page is hidden | no | unreviewed |
| commit a9cb646df | ? | Profiles: unloading an idle profile never closes a page that asks first or one whose history didn't save | no | unreviewed |
| commit fd40318fc | ? | Linux sidebar hover card: guard the close on a straight move into the page, and drop the stale known-gap note | no | unreviewed |
| commit e231d43aa | ? | Phones: a page is covered by its tab's face until it paints, then the cover fades in 180 ms, as Compose's PageCover does | no | unreviewed |
| commit b1fe725a1 | ? | Merge the Windows branch (bf509b53a, telemetry wording rules) into t3/windows-meadow | no | unreviewed |
| commit 52e6c3d67 | ? | Linux engine: hover ends over a page, unhandled Escape, app activation, small windows, report transport | no | unreviewed |
| commit 31b8015af | ? | Videos: fixes-0247n3 re-cut so the "nothing happens" fixes read at a glance | no | unreviewed |
| commit ada219493 | ? | Perf: native-bench measures the profiles no window shows, and the cost of going back to one | no | unreviewed |
| commit daeebad4f | ? | Profiles: a profile no window has shown for a chosen time can unload, and loads again when opened | no | unreviewed |
| commit bf291deab | ? | Window resize: Option and Option+Shift resize from the centre smoothly instead of jumping (#1780) | no | unreviewed |
| commit f72e5f91c | ? | Phones: render tests also run as a release build, which fails on the deck crash the way the phones did | no | unreviewed |
| commit 05ad73a77 | ? | CI: the ARM launch job checks out the import fixtures its launch check reads | no | unreviewed |
| commit 96855c92c | ? | Phones: a real Mac sync peer for a phone on adb, so a connected upgrade can be tested without a Mac | no | unreviewed |
| commit 8910b6b34 | ? | CI: an Android pull request builds and runs unit tests, and the emulator tests run on main in three jobs | no | unreviewed |
| commit e84dd5566 | ? | Videos: fixes-meet-auto-pip, the before-and-after film for Meet's auto PiP (#1793) | no | unreviewed |
| commit 6b1298cad | ? | Auto PiP: Google Meet pops out when you leave its tab (#1793) | no | unreviewed |
| commit 3f380ff68 | ? | What's Sent: main's sentences as main writes them, worded for Windows by one transform | no | unreviewed |
| commit 14a4f71f7 | ? | Release channels: one version and Stable/Nightly on Mac, iPhone and Android; Dev builds get their own icon | no | unreviewed |
| commit cee03ced7 | ? | Full screen: pop-ups open over the full-screen window, not on another desktop (#1741) | no | unreviewed |
| commit 6b3d2db57 | ? | Onboarding: HomeStep and SourceStep read the store without getState() (#1775) | no | unreviewed |
| commit 60ba06ffd | ? | Live folders: the Repositories submenu stays open while you pick repos (#1744) | no | unreviewed |
| commit 4120dc94a | ? | Sidebar text: titles fade over the same share of a glyph at every size (#1632) | no | unreviewed |
| commit ed57f87f5 | ? | Phones: connecting sync picks the folder first and keeps it across a failed try, as Compose's connect screen does | no | unreviewed |
| commit e247a469b | ? | Videos: fixes-0247n3, the before-and-after film for 0.2.47-nightly.3 | no | unreviewed |
| commit 22586260c | ? | Linux engine: Peek to other sites, Little Ardia new-tab links, status position, scroll bars, hardware | no | unreviewed |
| commit f7dc32ec3 | ? | Phones: render tests mount the deck and the other main surfaces in Jest, and the phone test run includes them | no | unreviewed |
| commit c7b7afdbd | ? | Downloads: quitting saves a running download's latest bytes, and a download pushed off the list drops its progress | no | unreviewed |
| commit 1336053c3 | ? | Linux: a visual and wording pass over every screen | no | unreviewed |
| commit 7c88a08a2 | ? | Idle: title-bar drag regions rebuild when the pointer can reach them, and AppleScript state is read only by scripts | no | unreviewed |
| commit 42bff3460 | ? | Picture in Picture: a click on the left or right side of the video skips 10 seconds (#1740) | no | unreviewed |
| commit 2dc75e1cb | ? | ardia browse: a click the page can't scroll to names the dialog or scroll lock holding it | no | unreviewed |
| commit 87d1bba37 | ? | Config problems: one toast that stays until the file is fixed, not a 3-second toast per problem | no | unreviewed |
| commit 415718c5a | ? | Linux engine: links from other apps, full screen, page edit commands, notifications, bang list | no | unreviewed |
| commit 746c35fc7 | ? | Phones: the deck opens again; it read a shared value before declaring it, and a check catches that | no | unreviewed |
| commit 2d64f5255 | ? | Memory Saver: past a budget of loaded tabs, the ones hidden longest sleep, so memory stops growing with every open tab | no | unreviewed |
| commit c9af32462 | ? | PiP: a dragged window keeps the grabbed spot under the pointer, and moves cost a tenth (#1607, #1312) | no | unreviewed |
| commit 208b7b550 | ? | Playing now card: the button under an arriving pointer keeps its action (#1613) | no | unreviewed |
| commit 38bc0c324 | ? | Phones: launch arguments, the onboarding step across a recreated activity, and the deck's screen-reader scroll actions use the new native pieces | no | unreviewed |
| commit 7ea1bd205 | ? | ardia theme set, get and unset: restyle Ardia from the terminal one key at a time | no | unreviewed |
| commit eb4f5e582 | ? | Linux engine: default browser, open at login, external links, wheel zoom, profile data | no | unreviewed |
| commit 5738e22e9 | ? | ardia browse: a covering layer whose id or class names consent counts as a consent layer | no | unreviewed |
| commit c2239a93a | ? | Bookmarks page: dragging a selection moves it at once, however many bookmarks it holds | no | unreviewed |
| commit 3fc4ab06f | ? | Phones: CompletingField, the search field's inline completion on Android (the code landed in 52379113c) | no | unreviewed |
| commit 4e6ea841a | ? | Phones: Android passes the capture scripts' Ardia and Browse launch arguments to the app, and ArdiaDemo turns on the sync demo | no | unreviewed |
| commit da0b480cd | ? | Phones: wrappers for the keyboard's target, picking the sync folder first, launch arguments, CompletingField, deck scroll actions and restorable state | no | unreviewed |
| commit 1a1afd72e | ? | Linux menus: a menu grows to fit its longest item | no | unreviewed |
| commit 12023acee | ? | Onboarding: the full walk-through is back, with the newer card, preview and redo | no | unreviewed |
| commit 0cc83c7ab | ? | Phones: widgets carry their day and night colours, so the launcher switches them without the app, and every update is logged | no | unreviewed |
| commit 352deef5a | ? | Linux: an installed Ardia starts on Ubuntu 24.04, with the sandbox on | no | unreviewed |
| commit cf03388fd | ? | Phones: the upgrade import survives a lifecycle write, honours the store's own decisions first, and offers Start Without Them only when native can open | no | unreviewed |
| commit cd4ce1106 | ? | Downloads: a running download no longer rewrites downloads.json or wakes the workspace store on every progress report | no | unreviewed |
| commit 665b8e268 | ? | Phones: the lab can make the Compose data unusable to show the import's failure screen, source() says how an upgrade finished, and the upgrade script covers the whole run | no | unreviewed |
| commit a954e7949 | ? | Onboarding: the full walk-through is back, with the newer card, preview and redo | no | unreviewed |
| commit 6cc2ffbf0 | ? | Docs: a tester step for the voice screen's dark backdrop in light mode | no | unreviewed |
| commit d828b1952 | ? | Phones: the tray drag no longer crashes a release build, and a test catches worklets that touch JS-only code | no | unreviewed |
| commit 16ba85266 | ? | Phones: the Expo app is versionCode 2, a lab Upgrade panel reads the Compose data, and docs have the upgrade tester script | no | unreviewed |
| commit 973dab63f | ? | Merge pull request #1690 from ardia-browser/t3/windows-engine-test-instance | no | unreviewed |
| commit cfc54fffe | ? | Windows pages: a page that closed before its queued move began is closed, not moved | no | unreviewed |
| commit 64a8985bb | ? | strip-bench: a launch that fails still quits the instances that did start | no | unreviewed |
| commit a136099c7 | ? | Docs: the Android tester script gains the look, frost over a page, telemetry, memory and the latest fixes | no | unreviewed |
| commit 22022c072 | ? | Demo: four web shim bugs the Linux port already fixed in its copies (#1555) | no | unreviewed |
| commit 7a1455547 | ? | ardia browse: fixes from a review of the overnight changes | no | unreviewed |
| commit 29ac8c8bf | ? | iPhone Browse for Me: Continue with ChatGPT, so answers come from the user's own plan | no | unreviewed |
| commit 56a1db823 | ? | Merge main into the media card loop fix | no | unreviewed |
| commit b34073ee4 | ? | Windows engine: the gate refuses aliases of the approved folder and more switches, and a test instance quits | no | unreviewed |
| commit 6727b99b9 | ? | Contributing: bug fixes only from outside the team, with labels instead of closing | no | unreviewed |
| commit c6ebf08a8 | ? | Phones: opt-in usage telemetry, off until the user chooses, on the Mac's consent model and event names | no | unreviewed |
| commit df995f4a7 | ? | Windows engine: the test gate judges the real process and folder, and closes the profile to outsiders | no | unreviewed |
| commit c6319f859 | ? | Windows CI: the test gate is checked against three walk-arounds, and stops only what it started | no | unreviewed |
| commit 7f1890656 | ? | Extensions: drop comments from the pin fix, per the no-comments rule | no | unreviewed |
| commit cdfeb1c4d | ? | Extensions: the app lists again once the toolbar model is ready | no | unreviewed |
| commit aa44da003 | ? | Phones: the licenses page lists the code that actually ships, generated from the bundle and the module's Gradle libraries | no | unreviewed |
| commit fd0bc5f9c | ? | A window made from tabs moved out of another keeps that window's hidden or shown tabs (#1712) | no | unreviewed |
| commit 64eac8fb4 | ? | Windows parity table: the rows say what was seen on d83398e1f | no | unreviewed |
| commit 4d7078d06 | ? | Crash context: of two samples taken in the same millisecond, the later one is the context | no | unreviewed |
| commit c84a22c99 | ? | Themes: a theme file sets fonts, sizes, spacing, layout and icons, not only colours | no | unreviewed |
| commit 3c6e5c89e | ? | docs/cli.md: take back two theme hunks from another session's uncommitted work | no | unreviewed |
| commit 9f34d5a80 | ? | Spotify: refuse Widevine on Spotify so it picks FairPlay; fix review findings | no | unreviewed |
| commit dd241b578 | ? | Docs: Android's system entry points in the Expo app, and their tester script | no | unreviewed |
| commit 36c1df5a9 | ? | Windows CI: a test instance's remote debugging is proven by the port answering, not by DevToolsActivePort | no | unreviewed |
| commit 658e59c1c | ? | Sync: the demo turns off when stopped, shows its new name, and keeps what it pins | no | unreviewed |
| commit b463f19bd | ? | Phones: the phone module's native modules are named ArdiaPhone*, so none collides with the Mac's | no | unreviewed |
| commit 337fc43a5 | ? | Windows engine: one test-instance decision, made before the app loads and handed to it | no | unreviewed |
| commit 080432bd9 | ? | Windows CI: the engine's test gate is checked with remote debugging and reauth=granted | no | unreviewed |
| commit eaef6c157 | ? | Windows doc: #1673's cause is the next profile's clipped sidebar page, fixed in #1686 | no | unreviewed |
| commit 6282afa4e | ? | Phones: apps/phone/src follows the conventions check, outside src/dev | no | unreviewed |
| commit f2088d290 | ? | Phones: a stalled sync status says how long ago at the moment it is sent | no | unreviewed |
| commit 2ade922a7 | ? | Phones: a store build's sync says nothing about the folder or the script in errors and logs | no | unreviewed |
| commit e57124fae | ? | WebKit media faults: count Spotify's key system answers through Safari's prefixed WebKitMediaKeys | no | unreviewed |
| commit 597acf387 | ? | Launch timing: drop the launch-sequence check that only reads back its own constants | no | unreviewed |
| commit aa6e12642 | ? | A profile deleted while its history or bookmarks are loading is not read after it left | no | unreviewed |
| commit e5b432c59 | ? | Phones: the one-time import from the SwiftUI app on iPhone | no | unreviewed |
| commit 811ffa468 | ? | Phones: the app's sync status default and test fixture carry inboxProblem | no | unreviewed |
| commit 5905785c5 | ? | Test launcher: the lsof port check also gets a 20 s timeout and three tries | no | unreviewed |
| commit 253515009 | ? | Phones: Spaces, the Mac's pinned tabs, bookmarks and open tabs | no | unreviewed |
| commit d0ea98f25 | ? | Phones: the rules behind sync in the app, tested against a two-Mac fixture | no | unreviewed |
| commit 5f86a1bff | ? | Windows test instances: the Sync key and the self-check stay with the test instance | no | unreviewed |
| commit 825a5b6cd | ? | docs/windows.md: Split View, Peek and private windows follow what is merged | no | unreviewed |
| commit 45ebdf560 | ? | ardia browse: read waits up to 5 s for a page that settles thin to fill in | no | unreviewed |
| commit 26c6f9ebd | ? | ardia browse: fixes for what BU Bench agents hit on real sites | no | unreviewed |
| commit 42cdfaed5 | ? | Page engine: Desktop Site fits the width, new searches start at the top, discards are logged, link downloads are named | no | unreviewed |
| commit a451d258a | ? | Phones: pages.evaluate and snapshot bytes on iPhone, find only on new text, and a kept page comes back live | no | unreviewed |
| commit 9a214f901 | ? | Windows engine: CI takes windows-engine-20261113-14; docs for the review fixes | no | unreviewed |
| commit 2dd9fcb55 | ? | ardia browse: fixes for the friction coding agents hit on the bench | no | unreviewed |
| commit bcf2314c0 | ? | Windows app links: deleted profiles stay closed, launches count when they happen | no | unreviewed |
| commit f3ebe58ff | ? | Reader: mobile Wikipedia's collapsed sections are part of the article | no | unreviewed |
| commit 9f093b27d | ? | Phones: snapshot options, loadHtml, scrollPosition, discardBackgroundPages and livePageIds on iPhone | no | unreviewed |
| commit ea5cf7a85 | ? | Phones: page lab fixes from the phone run, discarding background pages, and snapshots without app chrome | no | unreviewed |
| commit 23f4b3bb3 | ? | Phones: the iPhone page module gets the whole pages, blocking and downloads interface | no | unreviewed |
| commit fbed7c23f | ? | Windows sync: vault folders and files are reached only through open handles | no | unreviewed |
| commit 6db5b1768 | ? | Windows: views take the shared prop types | no | unreviewed |
| commit 23873df6f | ? | Merge main into peek-button-position | no | unreviewed |
| commit fcc8aca6d | ? | Animate remaining compact controls and fit native symbols | no | unreviewed |
| commit cc6afeae7 | ? | ardia.dev benchmarks: Nov 13 run on the Mac mini, Ardia from main with the new-tab fix | no | unreviewed |
| commit ed5473a67 | ? | Linux docs: the sidebar peek's two-tone strip and its fix | no | unreviewed |
| commit 1a57338fa | ? | Linux: a peek stays out when the pointer leaves through the top of its column | no | unreviewed |
| commit f6910b266 | ? | Linux: the native edge watch reveals a sidebar on the right too | no | unreviewed |
| commit e44de4eea | ? | Linux acceptance: fake Google suggestions on upstream's new endpoint | no | unreviewed |
| commit fd27833b5 | ? | Linux: field timing is a no-data stub, so Enter in a new tab's address bar navigates again | no | unreviewed |
| commit 24902ee6c | ? | Linux: telemetry is always on for the alpha | no | unreviewed |
| commit ba9fa75ff | ? | Linux: follow upstream's new main, and the review fixes | no | unreviewed |
| commit cea951c13 | ? | Linux: the ardia command, versioned release packages, userscripts, config and themes | no | unreviewed |
| commit 7a4b8b066 | ? | Linux: review fixes for the port, on the new upstream main | no | unreviewed |
| commit 1ad334c9f | ? | ArdiaCore for Linux: an Aura host inside Chromium's BrowserView | no | unreviewed |
| commit 7c8cae47f | ? | Merge pull request #1619 from maciekzygmunt/fix-multiwindow-sidebar-shortcut | no | unreviewed |
| commit 305b40cc9 | ? | Merge pull request #1456 from ardia-browser/codex/rename-text-baseline-1450 | no | unreviewed |
| commit 0dc0bd594 | ? | ⌘S hides the tabs in its own window only, as in Dia | no | unreviewed |
| commit 4d374be27 | ? | Media card: the countdown restarts when a looping video does | no | unreviewed |
| commit da2de17b3 | ? | ardia browse: a crashed tab recovers when anyone reloads it, off-screen state comes from the engine, the lease follows the off-screen tabs, and a later owner keeps its grace | no | unreviewed |
| commit 5cfd35bae | ? | ardia browse set viewport: off-screen tabs stay out of a quit's restore list, every one is remembered and owned, and a crashed tab reloads at once | no | unreviewed |
| commit 5e8568ee1 | ? | ardia browse set viewport: back over the token connection, on a tab taken into an off-screen automation window | no | unreviewed |
| commit e84c779c5 | ? | New tabs a page didn't open from a click paint 200 ms sooner | no | unreviewed |
| commit 012644e4a | ? | Windows: Sync with the Mac's vault through any folder | no | unreviewed |
| commit 86ddab276 | ? | iPhone: the bottom bar reaches both screen edges on iPhone Duo (#1512) | no | unreviewed |
| commit 75be74368 | ? | Merge #1531 (with #1504's review fixes) into the exports branch | no | unreviewed |
| commit 60a4f408a | ? | Merge #1504's review fixes into the Peek branch | no | unreviewed |
| commit 96ea0a0ac | ? | Spaces: a wheel mouse's horizontal scroll pages the way it scrolls, with natural scrolling on or off | no | unreviewed |
| commit ecdeaefc3 | ? | iPhone: a page starts below the status bar again | no | unreviewed |
| commit 68d350005 | ? | Downloads: rows the launch replay already doubled are restored once; panel cause types come from the counters | no | unreviewed |
| commit e7f251520 | ? | ardia browse set viewport: gated over the token connection again, and the restore code can't run while it is | no | unreviewed |
| commit 98d474a2b | ? | Clean-up suggestion: Don't show again, a shorter card, and Undo | no | unreviewed |
| commit 65094fd74 | ? | Merge #1455's retry fixes into the page-windows branch | no | unreviewed |
| commit 93757046e | ? | Windows: a reopened page shows where it was asked, and hears ready once | no | unreviewed |
| commit e9f6effb2 | ? | Windows: hide what the parity walk found doing nothing, fix copy that names the Mac, and record what works | no | unreviewed |
| commit 53aa45e4b | ? | Windows import: Arc and Zen spaces, Firefox and Zen passwords and cookies | no | unreviewed |
| commit 80bd2b660 | ? | Merge pull request #1270 from narasaka/nathan/fix-omnibox-delete-cursor | no | unreviewed |
| commit 65e446a0c | ? | fix: exclude discarded tabs from tab switcher | no | unreviewed |
| commit 1ef4dc636 | ? | Telemetry: count protected-media refusals in popup windows by key-system family and listed site | no | unreviewed |
| commit ea0704f77 | ? | ardia browse set viewport: back on over the token connection, held behind a gate that verifies the displayed frame | no | unreviewed |
| commit 218957678 | ? | Merge pull request #1447 from ardia-browser/t3/windows-engine-unblocked-calls | no | unreviewed |
| commit 945ec2c66 | ? | Telemetry: count WebKit media faults on streaming sites (key-system answers, media errors, play rejections) | no | unreviewed |
| commit 8f4875e7c | ? | Command bar: its field editor records undo, so ⌘Z and Edit › Undo / Redo work while it has focus | no | skipped-needs-probe (from results/patches_rows.md) |
| commit 4d2a5d2c0 | ? | Videos: the about:blank fix filmed, in fixes-0246-about-blank and release-0246 | no | unreviewed |
| commit 071394417 | ? | ardia browse set viewport: gated over the token connection again for 0.2.46, as in 0.2.45 | no | unreviewed |
| commit 301206889 | ? | menus-test: picks submenu choices by title, reads the clipboard through readText, and knows New Tab reuse | no | unreviewed |
| commit 4aff6b021 | ? | ardia browse set viewport: a page is reported before any native path shows it, and never drawn at the emulated size | no | unreviewed |
| commit 5ec3ed32c | ? | Engine: a DevTools mouse drag released on another widget no longer crashes the browser, and drops its own data | no | unreviewed |
| commit 481ef5717 | ? | tab-drag-test: up to date with tabs switching on mouse down and New Tab reuse; the dev drag goes through the application | no | unreviewed |
| commit 6d8e3186b | ? | ardia browse set viewport: only on a tab nobody can see, and a tab that comes into view gets its size back for good | no | unreviewed |
| commit f213b3644 | ? | ardia browse set viewport: a tab the user takes over gets its size back, and a renderer crash doesn't keep the size | no | unreviewed |
| commit 8b147fddb | ? | Telemetry: count password saves refused or not stored in time, per import | no | unreviewed |
| commit d83c1796f | ? | Lockfile: the React Native patch's hash after #1449's hover change and the click fixes merged | no | unreviewed |
| commit 2ce05fe49 | ? | Windows package: native module types come from the shared contracts | no | unreviewed |
| commit acb7342a7 | ? | Windows engine: CI takes windows-engine-20261113-3 | no | unreviewed |
| commit 7e9f1dc6e | ? | Telemetry: log lines carry the cleaned message and code of an Error logged beside them | no | unreviewed |
| commit 0f40f973b | ? | Fix sidebar rename text alignment | no | unreviewed |
| commit ce0e35bff | ? | ardia browse set viewport: allowed on the token path, only on a tab the command opened | no | unreviewed |
| commit 6f4e18346 | ? | ardia windows: looking up a tab's DevTools target no longer turns a loading link-opened tab into about:blank | no | unreviewed |
| commit f6b1cd4c9 | ? | ardia tabs --usage and --pid: each tab's process, CPU and memory, and the tabs behind a pid | no | unreviewed |
| commit 4f1e17479 | ? | ardia browse: a tab Ardia detaches mid-command fails at once, and a multi-page read reads that page again | no | unreviewed |
| commit 31e64925c | ? | Ratchet: 0.2.46's feature costs, 28 ceilings raised by reason | no | unreviewed |
| commit d3255ca3b | ? | Engine: a DevTools drag has one owner, ends in the frame it started in, and its late replies can't crash | no | unreviewed |
| commit 479b66c28 | ? | Focus: take focus from the lingering pane after the page is unhidden, and test a real click | no | unreviewed |
| commit f2369c4c0 | ? | Windows: Ardia registers as a browser and knows when it is the default | no | unreviewed |
| commit 33e8709be | ? | iPhone: pages lay out above the bottom bar, and the bar waits for the find panel to leave | no | unreviewed |
| commit 6464df8ee | ? | Telemetry: count the stuck page drags the engine ended | no | unreviewed |
| commit 2ff079b97 | ? | Videos: release-0246, the 0.2.46 before and after film | no | unreviewed |
| commit 4ec0204e1 | ? | Merge pull request #1414 from ardia-browser/t3/windows-launch-split-updater-fixes | no | unreviewed |
| commit 6b08ba9b4 | ? | iPhone sync: Pin to Mac pins a page once, a corrected phrase joins again, and Macs show no stale time | no | covered (from results/ts_sync_rows.md) |
| commit 4a2419e63 | ? | Merge pull request #1409 from ardia-browser/t3/fix-windows-engine-bugs | no | unreviewed |
| commit ae828a274 | ? | Windows import: close Greptile's review of #1357 | no | unreviewed |
| commit c0cfe89bc | ? | Video upscaling test: a real tab share closes the gate and opens it again | no | unreviewed |
| commit ce8de059b | ? | ardia CLI: installing it gives coding agents the skill, and the skill asks for traced feedback | no | unreviewed |
| commit 16a9515e5 | ? | Windows: a link given on the first launch opens, and the updater uses the shared types | no | unreviewed |
| commit 8344d4a6c | ? | Merge pull request #1340 from luangjokaj/fix/top-apps-tiles-icon-only | no | unreviewed |
| commit ee508cc8b | ? | Windows engine: CI takes windows-engine-20261112-1 | no | unreviewed |
| commit 716373687 | ? | Merge main into fix/top-apps-tiles-icon-only | no | unreviewed |
| commit 6da58767c | ? | Merge pull request #1238 from luangjokaj/fix/group-glow-clip | no | unreviewed |
| commit c3f812398 | ? | Merge pull request #1403 from narasaka/nathan/fix-webkit-pip-back-to-tab | no | unreviewed |
| commit 22faa1216 | ? | Merge pull request #1310 from narasaka/nathan/fix-webkit-ctrl-tab | no | unreviewed |
| commit fb2c6d5f4 | ? | Merge remote-tracking branch 'up/main' into nathan/fix-webkit-ctrl-tab | no | unreviewed |
| commit 49783d7db | ? | Merge pull request #1258 from narasaka/nathan/fix-webkit-auto-pip-paused | no | unreviewed |
| commit 18cefdd8b | ? | Videos: fixes-0246n7, the before-and-after film for 0.2.46-nightly.7 | no | unreviewed |
| commit 87e369209 | ? | Merge main into fix/group-glow-clip | no | unreviewed |
| commit 4c5d9a375 | ? | Report a Problem: a recording draws only its own window, its PiP and its child windows, and pages hidden means no page pixel | no | unreviewed |
| commit c7a8ea5ed | ? | Merge remote-tracking branch 'origin/t3/windows-linux-release-priority' into t3/fix-windows-engine-bugs | no | unreviewed |
| commit 0396c7147 | ? | Keyed tab watch: icons without given marks subscribe, and closing a duplicate's source wakes it | no | unreviewed |
| commit 29c3ab198 | ? | Merge pull request #1315 from ardia-browser/t3/windows-settings-visual-fixes | no | unreviewed |
| commit 7680291e8 | ? | Sidebar rows and tab hooks subscribe by key: a switch or a new tab costs the same at 20 or 200 tabs | no | unreviewed |
| commit 4f8f2a540 | ? | Updates: Check Now shows a running check as progress, never dimmed | no | unreviewed |
| commit c30fdae3e | ? | Merge the Windows branch into t3/windows-settings-visual-fixes | no | unreviewed |
| commit eb51905fb | ? | Merge pull request #1305 from ardia-browser/t3/fix-windows-page-bugs | no | unreviewed |
| commit 535d77e5f | ? | Settings search: results that land on the same place collapse into one | no | unreviewed |
| commit 666be6d33 | ? | Diagnostics ask: bottom-left of the New Tab page, never near the command bar | no | unreviewed |
| commit fe3d0d026 | ? | Onboarding step 3: one column, sharing card right under the choices | no | unreviewed |
| commit 94ab8ec3c | ? | Onboarding: every step fits at the minimum window size | no | unreviewed |
| commit 0806a7a1a | ? | Launch telemetry: perf_launch splits the time before JS into the engine, the early window and React Native's start | no | unreviewed |
| commit 3599eb105 | ? | Zen import: each profile's and container's spaces, pins and Essentials go to their own Ardia profile | no | unreviewed |
| commit a6fdab962 | ? | Videos: theo-fixes, Theo's twelve complaints before and after | no | unreviewed |
| commit dacc67994 | ? | Report a Problem: the recording shows Picture in Picture, hidden like a page unless pages are included | no | unreviewed |
| commit d67ba41ed | ? | Nightly 0.2.46-nightly.6 notes: the Report a Problem draft fix | no | unreviewed |
| commit be7e6e8dc | ? | Report a Problem: name which backend failed, keep reports when an optional one is down, and keep the draft | no | unreviewed |
| commit 3b2db21f5 | ? | Merge remote-tracking branch 'origin/t3/windows-linux-release-priority' into t3/fix-windows-page-bugs | no | unreviewed |
| commit ed8b445fb | ? | Unread badges: off by default, and a calm, legible count when on | no | unreviewed |
| commit 172a2fda1 | ? | Tabs: switch on mouse down, as Chrome, Safari and Arc do | no | unreviewed |
| commit 848505ba7 | ? | Links from other apps: one Little Ardia switch, and search finds it | no | unreviewed |
| commit f44bb5a11 | ? | Settings: Redo Setup… walks through onboarding again from your settings | no | unreviewed |
| commit 380bd1b13 | ? | Sidebar address bar: extensions on an empty tab; Windows: a download from a new tab leaves no blank tab | no | unreviewed |
| commit 670963259 | ? | Onboarding: three steps for everyone, the rest behind Customize more | no | unreviewed |
| commit dc79a3f19 | ? | Settings search: rank by relevance, show the match, preview the pick | no | unreviewed |
| commit bcb5c1354 | ? | Updates: switching the channel checks the new channel at once and says what it found | no | unreviewed |
| commit a4f2ca2e1 | ? | Windows: delete a profile by its folder only when its id maps to it exactly | no | unreviewed |
| commit ae9f73be4 | ? | Onboarding: Liquid Glass reads as glass at a glance in Glass or classic? | no | unreviewed |
| commit c463d559f | ? | Onboarding: the Import card on step 1 stays in view above Continue | no | unreviewed |
| commit db2604925 | ? | WebKit Auto PiP: pop out only a video that is playing when you leave | no | unreviewed |
| commit a433c29b0 | ? | PiP: measure the window's framing from WindowServer captures (pip-framing) | no | unreviewed |
| commit 89906fef8 | ? | Page popovers open beside their button when the sidebar is on the right | no | unreviewed |
| commit 7c854a066 | ? | Search suggestions go through the browser, not React Native's fetch | no | unreviewed |
| commit e569b033f | ? | Sidebar: the New Tab row stops looking highlighted once the pointer leaves | no | skipped-needs-probe (from results/patches_rows.md) |
| commit c0725465e | ? | Onboarding: Helium is found on this Mac and imports from there | no | unreviewed |
| commit 9c752dc5c | ? | Onboarding: Glass or classic? previews each choice with the app's own glass | no | unreviewed |
| commit 6984a4ca8 | ? | Omnibox: a click on the address edits it in place; ⌘L follows it | no | unreviewed |
| commit 4d65efa71 | ? | Extensions telemetry: a private window first no longer hides the profile's report, and a reason counts once per extension | no | unreviewed |
| commit 004fcffca | ? | Extensions: a profile keeps its extensions when the Safe Storage key changes | no | unreviewed |
| commit fd7df52d3 | ? | Windows self-check: a decoy folder and a held earlier removal, against the current profile folder removal | no | unreviewed |
| commit 24dac9d17 | ? | Windows animations: review fixes, frame counts in telemetry, and a self-check | no | unreviewed |
| commit 445a40b79 | ? | Linked issue check: a stacked PR's `Closes #N` counts | no | unreviewed |
| commit 2acfd1df3 | ? | Auto PiP on an app switch: pop the video out only if its window is out of sight | no | unreviewed |
| commit afd2b148e | ? | Unread badges: turn them off for chosen sites, or everywhere | no | unreviewed |
| commit 39bd20623 | ? | Location: allowing a site asks macOS for Ardia's location access | no | unreviewed |
| commit a86462758 | ? | Auto PiP: keep watching the window server while AppKit says occluded; only opaque normal windows cover | no | unreviewed |
| commit 45a670527 | ? | Auto PiP: a window still on screen keeps its tab, whatever AppKit's occlusion says | no | unreviewed |
| commit d2624700c | ? | Auto-hide sidebar: only the edge reopens a sliding peek; the peek keeps the theme gradient | no | unreviewed |
| commit b0d248ae2 | ? | ⌃Tab: a tab opened behind joins the recent order only once it is shown | no | unreviewed |
| commit 39385ca85 | ? | AGENTS.md: the owner's real browser data may be used for debugging | no | unreviewed |
| commit cc26a1d3b | ? | Sidebar: a group's first tab keeps its glow after the group is folded and opened again | no | unreviewed |
| commit 48498759c | ? | PiP: switching to another app pops the playing video out; a Dock click with Little Ardia shown leaves it in front | no | unreviewed |
| commit d5aa2580f | ? | Settings search: hovering a result no longer drags the list around | no | unreviewed |
| commit 24e6287a7 | ? | Merge pull request #1216 from FedyaLight/fix/collapsed-group-retain-active | no | unreviewed |
| commit c17cd4fb6 | ? | Site: the CLI charts' hidden data table no longer paints its caption over the card in Firefox | no | unreviewed |
| commit cae56076b | ? | Merge pull request #1225 from ardia-browser/fix/cmdt-empty-page-1224 | no | unreviewed |
| commit 05697bc15 | ? | Merge pull request #1219 from narasaka/fix/webkit-tab-space-switch | no | unreviewed |
| commit 3a8a85fbb | ? | Merge pull request #1209 from mantrakp04/fix/sidebar-stuck-ghost | no | unreviewed |
| commit f580d6535 | ? | Merge pull request #1182 from mantrakp04/fix/webkit-auto-pip | no | unreviewed |
| commit d10c2dc75 | ? | Fix auto PiP notification test assertion | no | unreviewed |
| commit 84dbe2fd2 | ? | Fix WebKit auto PiP notification name | no | unreviewed |
| commit 36ef2c3fd | ? | Merge pull request #1205 from mantrakp04/fix/pip-dock-focus | no | unreviewed |
| commit cb5155838 | ? | Dock: a click brings the main window forward while a video plays in Picture in Picture | no | unreviewed |
| commit 4905ec083 | ? | Merge pull request #1203 from mantrakp04/fork-ui-fixes-1107 | no | unreviewed |
| commit f1368eba7 | ? | Hover probe: catch the lost-hover state in the field and repair it on a click | no | unreviewed |
| commit f3013ed90 | ? | Content blocker: Settings toggles save even while uBlock Origin reloads its lists | no | unreviewed |
| commit 5e2f7c8fb | ? | Windows: pages sit where the UI puts them at any display scale, and test launches get the Mac's switches | no | unreviewed |
| commit 1a447932e | ? | Windows engine: the ac_* calls build on Windows and answer through engineCall | no | unreviewed |
| commit 0a848e6c5 | ? | Windows: the app draws its own window buttons, so no band sits above the page | no | unreviewed |
| commit 3909cd8fc | ? | Merge pull request #1176 from mantrakp04/fix/sidebar-tab-group-polish | no | unreviewed |
| commit 5e1e1d408 | ? | Translate: a translation's model work opens with it and is cancelled whenever it ends | no | unreviewed |
| commit 5d2d056f1 | ? | Translate: works again before macOS 26.4, each node gets only its own tagged words, late work for a released translation never starts | no | unreviewed |
| commit cac4e0aff | ? | Translate: a styled answer that doesn't map back never blanks a node, released translations stop the model | no | unreviewed |
| commit a05e732b9 | ? | Translate: a stale failure can't undo a newer translation, one document watcher per tab, styled long paragraphs capped too | no | unreviewed |
| commit 76f9b3015 | ? | Translate: no passage dropped, no stale answer applied, a new document ends it at once | no | unreviewed |
| commit ee8d96219 | ? | Translate: each passage shows as the model answers it, on-screen text first | no | unreviewed |
| commit 0d4d273c5 | ? | Window resize: the window's views stop re-rendering on every resize step, so a tiled divider drag keeps up | no | unreviewed |
| commit c487cee46 | ? | TextInput: a selection-only update sends no text, so it can't replace marked text | no | skipped-needs-probe (from results/patches_rows.md) |
| commit 34822fc2e | ? | Hide toolbar while scrolling: a scroll move against the wheel's direction is the page's, so a chat no longer bounces the bar | no | unreviewed |
| commit 246e5e778 | ? | Web Store: an install goes on with the default icon when the listing's icon can't be fetched | no | unreviewed |
| commit d16ec1bf1 | ? | Auto-hide tabs: the saved copies and the launch window follow the setting too | no | unreviewed |
| commit df9b9c0e6 | ? | Extensions: a private window shows every extension allowed in incognito, not only split-mode ones | no | unreviewed |
| commit 742608a92 | ? | Screen sharing: screens and windows ask for Screen Recording, and Ardia's own windows can be shared | no | unreviewed |
| commit b756cf321 | ? | Calendar: Connect opens the Calendars privacy pane when macOS won't ask, and says why | no | unreviewed |
| commit dadeca169 | ? | Command bar: Korean keeps composing after a syllable commits | no | skipped-needs-probe (from results/patches_rows.md) |
| commit dda2c51cc | ? | Split view: ⌘W closes the focused pane only; closing a window never loses another profile's shared tabs | no | unreviewed |
| commit 6231ca098 | ? | Arc import: split views come over as splits, and no pinned tab is dropped | no | unreviewed |
| commit fd945bc7a | ? | Sync: a cycle that writes no snapshot never removes one, so concurrent idle pruning can't empty the folder | no | unreviewed |
| commit 57a7927f5 | ? | Sync: write a full snapshot only once enough has changed, not every 10 minutes while browsing | no | unreviewed |
| commit 21384b9be | ? | Bookmarks bar: an untitled bookmark shows only its favicon | no | unreviewed |
| commit 6760f7c94 | ? | ardia browse: a refused command says the engine's reason, and the release smoke runs it over the token connection | no | unreviewed |
| commit 553d40b3b | ? | Merge pull request #1151 from mantrakp04/fix/page-frame-concentric-corners | no | unreviewed |
| commit 2ab2661df | ? | Revert "Nightly 0.2.46-nightly.3" | no | unreviewed |
| commit 33eda676e | ? | Sidebar: room for the selected glow at the list's bottom; footer Downloads concentric | no | unreviewed |
| commit eb62d94b0 | ? | Chromium for Windows: a runnable package, and ARM64 | no | unreviewed |
| commit 6c7d3112b | ? | Windows: sixteen views drawn in TypeScript, and the first module fixes | no | unreviewed |
| commit ce3c32f77 | ? | Windows: the app opens its own windows | no | unreviewed |
| commit 60aaaa4db | ? | ardia browse: fewer agent turns on the bench's losing tasks | no | unreviewed |
| commit cba28a9c8 | ? | Closing a window takes 19 ms instead of 4 s, so reopening it keeps Back | no | unreviewed |
| commit 02393b7b6 | ? | Videos: one shared fixes film, five unrenderable compositions out, the 0.2.44-nightly.2 film shows its real version | no | unreviewed |
| commit 9e2c5c3ac | ? | ArdiaCore: window-close observer removed with its controller, one writer for native-messaging manifests, spike fixture moved into the package | no | unreviewed |
| commit fd0f62948 | ? | Browser state: live folders save at quit, the hooks approval notice survives a windowless launch, split and peek ordering fixes | no | unreviewed |
| commit 474c6118c | ? | Audit: videos — silent films render, a missing font fails at once, no hard-coded checkout path | no | unreviewed |
| commit e4b84872a | ? | Audit: site and dashboard — fix the release-notes grass path, remove the dead loop video, redeploy the dashboard on shared-file changes | no | unreviewed |
| commit 3737e1b79 | ? | Audit: browser app — drop dead exports, props and tokens, fix a popover leak and per-save rework | no | unreviewed |
| commit 96b8c6e3e | ? | Ardia for iPhone (#380) | no | unreviewed |
| commit e939a00dd | ? | Perf: the 0.2.45 gate passes after the TPM benchmark fix | no | unreviewed |
| commit 83a7fc825 | ? | Release notes 0.2.45: Faster, the upscaler and badge crash fixes, Arc's selected tab | no | unreviewed |
| commit 71c273239 | ? | Engine: no crash on badge options in a tabless window, no TPM benchmark | no | unreviewed |
| commit 7675e1c70 | ? | Ratchet: 0.2.45's accidental launch, tab-switch and hover work removed | no | unreviewed |
| commit f8aaa24c3 | ? | Engine: Chromium 157.0.8103.38 on Helium 0.21.1 | no | unreviewed |
| commit 9e8871456 | ? | Videos: release-0245, the 0.2.45 before and after film | no | unreviewed |
| commit 02ea33c21 | ? | Scroll benchmark: a pdf/trackpad case that records main-frame and draw rates for the PDF viewer and its content frame | no | unreviewed |
| commit 11426ec7b | ? | Telemetry: record Top Apps sharing counts at launch, on sync changes and when circles copy tiles | no | unreviewed |
| commit d528c3509 | ? | Web notifications: record why macOS refuses one and count the ones the page script sees | no | unreviewed |
| commit bc647261a | ? | Profile switch: record the native swap time (swap_ms, profile_loaded, held_timed_out) | no | unreviewed |
| commit 3986b132e | ? | ardia tabs/groups: fix the seven review findings on c2270467b | no | unreviewed |
| commit c2270467b | ? | ardia tabs, groups and apply: organize tabs and groups from the CLI | no | unreviewed |
| commit 20fe7dffc | ? | Window title: refresh on tab removal, popups use the override, forget closed windows, bump the native API | no | unreviewed |
| commit 0d8ed3a56 | ? | Window drag: place a pointer held when the display link goes quiet once the stall is up | no | unreviewed |
| commit e8474ad9b | ? | Peek: the hidden sidebar stays out with the pointer just past the window's bottom or top edge | no | unreviewed |
| commit d3d50e87c | ? | Full screen: traffic lights work like Arc's, from macOS's own title bar | no | unreviewed |
| commit 5121a81c9 | ? | Top Apps: a tile's hover card clears the sidebar; a slept tab drops its camera dot | no | unreviewed |
| commit 9f86ae8e9 | ? | Top Apps: a selected tile with a black icon gets a visible ring | no | unreviewed |
| commit 92165abd7 | ? | PiP: marked as a non-activating panel before it first shows, so it floats over full-screen apps | no | unreviewed |
| commit e2f5c145a | ? | Docs: the activate-then-discard row says what was verified and what is left for a person | no | unreviewed |
| commit 1a30d1b71 | ? | Command panel: drop the command_bar_opened diagnostics, keep the fix to what the panel really draws | no | unreviewed |
| commit 8cc950029 | ? | Copy Diagnostics: record pointer history, press-loop state and swallowed clicks | no | unreviewed |
| commit 1eef7a270 | ? | History: count and report changes the list misses | no | unreviewed |
| commit 6c52fb070 | ? | Film: before and after for 0.2.45-nightly.4 | no | unreviewed |
| commit c27105bcf | ? | Report a Problem: one sheet for bugs, slowness and ideas, with a page-safe window recording | no | unreviewed |
| commit bd239b5bf | ? | Feedback scrubbing and ID reset: review fixes | no | unreviewed |
| commit efa56a4b4 | ? | Telemetry: session ids, a 7-day local copy, the 14-day watch and anonymous names in Privacy | no | unreviewed |
| commit dda56f79a | ? | Dashboard: People, Feedback inbox and Regressions pages | no | unreviewed |
| commit 2c8d59136 | ? | Feedback issues: labels by the repo's rule | no | unreviewed |
| commit 4b7973c3c | ? | Feedback service: Report a Problem's backend at /api/feedback | no | unreviewed |
| commit d9b0a0e84 | ? | PiP: floats over other apps' full-screen Spaces, as Safari's does | no | unreviewed |
| commit abe9b77b0 | ? | AGENTS.md: demo films double as UX reviews; report after-state issues to the main agent and re-render on fixes | no | unreviewed |
| commit 17266a830 | ? | Telemetry: one install id for life, kept through updates and sharing toggles | no | unreviewed |
| commit 1adec780e | ? | Film: before and after for 0.2.45-nightly.3 | no | unreviewed |
| commit b0a44db19 | ? | Telemetry: no native exception reasons, crash context only from before the crash, opt-out forgets presses | no | unreviewed |
| commit d3db20bd9 | ? | Peek: reroute only links the user opened, judge the landing once, keep private windows' tabs | no | unreviewed |
| commit 462732bf9 | ? | Telemetry: helper crashes, crashes after an update, crash context and hardware for opted-in users | no | unreviewed |
| commit c1466551f | ? | WebKit tabs: 英数 and かな switch the input source | no | unreviewed |
| commit e6ccf78d7 | ? | Top strip: the tab hover card sits under the strip and takes no presses; a split pane's drifting click opens it | no | unreviewed |
| commit e8f414312 | ? | New Tab page: dropped files, links and text open in that tab | no | unreviewed |
| commit 0049b48f2 | ? | Unread badges: review fixes (discards, held pages, WebIDL, load, baselines) | no | unreviewed |
| commit c486e30a4 | ? | Peek: links from pinned tabs to other sites peek however the page opens them; new-tab links can open in a Peek or Little Ardia | no | unreviewed |
| commit 3b2d1ad91 | ? | CLI read/script: hash-route links are links, and same-document navigations wait for the route | no | unreviewed |
| commit ba960824b | ? | Appearance: a slider for the page frame, down to edge to edge | no | unreviewed |
| commit d940ea25d | ? | Pinned tabs: a pinned tab that left its URL shows "/" and the page it is on, as Arc does | no | unreviewed |
| commit e5c3bce15 | ? | Tabs: a tab with a Peek open shows the peeked page's favicon, as Arc does | no | unreviewed |
| commit 82a3d7314 | ? | Sidebar: the selected tab always stands out from the sidebar, near-black and near-white profiles included | no | unreviewed |
| commit cfb70b2b6 | ? | Unread badges on tabs, pinned tabs and Top Apps | no | unreviewed |
| commit c89052de9 | ? | Sidebar: shared Top Apps hold still while paging between profiles | no | unreviewed |
| commit d18e892c9 | ? | ardia feedback: redact everything after the first credential word | no | unreviewed |
| commit 72cceb3f1 | ? | CLI browse: suggestions that change only attributes count as fresh | no | unreviewed |
| commit e7a83a503 | ? | ardia computer: verify every driver app before running it, recoverable app swap, trusted shim launcher | no | unreviewed |
| commit 84aadc88f | ? | ardia skills: adopt an unmarked copy only when every file's hash is one we shipped | no | unreviewed |
| commit 8eca9d708 | ? | CLI browse: Codex round 2, fresh option content, owned popups, redaction before cuts | no | unreviewed |
| commit f4ea0d265 | ? | CLI read/script: temp tabs owned in the registry, no nested batch, cap and redaction fixes | no | unreviewed |
| commit 0e150f7a8 | ? | Dashboard: Agent feedback panel on Errors | no | unreviewed |
| commit 38c49fd91 | ? | Sidebar: thousands of tabs no longer crash the app out of memory at launch | no | unreviewed |
| commit 7c066f805 | ? | Images: a network task is retained and running before its handler can finish it | no | skipped-needs-probe (from results/patches_rows.md) |
| commit 3e4317c52 | ? | ArdiaCore: a window's closing Browser takes no more tabs | no | unreviewed |
| commit c7ba7d729 | ? | Images: a cancelled image load no longer frees the network callback it is running | no | skipped-needs-probe (from results/patches_rows.md) |
| commit cbbcb3d5c | ? | Window close: two windows sharing tabs both close when closed back to back | no | unreviewed |
| commit 352bcfd44 | ? | Control pill: name the app running the ardia command | no | unreviewed |
| commit fcdb61d90 | ? | Engine: Widevine answers as supported, so Apple's store checkout works | no | unreviewed |
| commit 926314edf | ? | Tabs: a click that drifts a few points still opens the tab | no | unreviewed |
| commit e7e2d01db | ? | Docs: fix the grammar of the keep-old-frame patch row in the engine build table | no | unreviewed |
| commit 19dbcf753 | ? | App icon: one style watcher re-applies the icon on every change, tested with XCTest | no | unreviewed |
| commit ac96727d7 | ? | Keep-old-frame patch: measured on a Mac, overlap the release, keep an inherited frame | no | unreviewed |
| commit 422805b14 | ? | Video upscaling: software-decoded videos no longer turn into scanline garbage | no | unreviewed |
| commit 25556b59e | ? | Window close test: cancelling the warning keeps the window and its tabs | no | unreviewed |
| commit 3861a57f3 | ? | Engine: chrome.action.openPopup() in a window with no tab answers an error instead of crashing | no | unreviewed |
| commit a32e070f0 | ? | Engine: Cast media remoting is refused instead of crashing when the browser has no BrowserView | no | unreviewed |
| commit 056ba4d2c | ? | Sync: Save Recovery Kit and Copy Recovery Code are off while this Mac is locked | no | unreviewed |
| commit 94a1f46b7 | ? | ardia command: HTML5 drag interception is allowed on the token path | no | unreviewed |
| commit 68e201189 | ? | ardia command: a drag's press is the session's own and its move came from DevTools; 64-bit trace ids; nested input keeps its id | no | unreviewed |
| commit b4fca04e3 | ? | ardia command: drag provenance follows the press Blink stored, the held press is kept, and only dispatched events count | no | unreviewed |
| commit eb2f903ea | ? | ardia command: a drag goes to a CDP session only if its own press and move started it | no | unreviewed |
| commit 270cc094a | ? | Bookmarks page: ⌘A selects a whole folder, ⌫ deletes it, and thousands of bookmarks open without crashing | no | unreviewed |
| commit 4ba9a22f4 | ? | ardia command: a held CDP press no longer captures someone else's drag, and a visible-tab hold takes no wake lock | no | unreviewed |
| commit 4f8df72eb | ? | ardia browse: HTML5 drag through interception, background tabs say how to take input, and new lock files survive racing creators | no | unreviewed |
| commit 11a9280b2 | ? | ardia skill: agents keep Ardia's memory of each site and use it before exploring | no | unreviewed |
| commit c27d62cec | ? | ardia CLI: opt-in crash reports, usage and timings, sent like the app's | no | unreviewed |
| commit 9a23546a5 | ? | ardia browse: an action's network cleanup finishes before the next command, and secrets are masked before URLs are cut | no | unreviewed |
| commit 4f592f5b2 | ? | ardia browse: actions report what changed, fill sets date and time inputs, auto-attach, notes, output cap | no | unreviewed |
| commit ea3aee87f | ? | Bonzai PRs get verified on a Mac with full send | no | unreviewed |
| commit 05e533254 | ? | ardia CLI: exec removed, pinned and history commands, shared flags anywhere, notes wired | no | unreviewed |
| commit 253990ddd | ? | Vouch: pull requests come from vouched contributors (#924) | no | unreviewed |
| commit 13ff3d86e | ? | Passwords: a login saves under the origin Chrome keeps, and a late save result no longer closes a dismissed sheet | no | unreviewed |
| commit bb53064d8 | ? | Videos: fixes-0245n1, the 0.2.45-nightly.1 before and after film | no | unreviewed |
| commit 23fca0317 | ? | Release checks: the two native files over 600 lines split, demo and engine API types caught up | no | unreviewed |
| commit b6089ec9b | ? | Peeking sidebar: the back/forward history menu opens beside it and keeps it out | no | unreviewed |
| commit 023a82e9c | ? | Window drag: the loop holds every echo of its own placements for a bounded drain, and serverWindowDrag off is a full rollback | no | unreviewed |
| commit dd1ee97ff | ? | WebKit blocker: trusted-site redirects, priority for exclusion rules, trusted popups | no | unreviewed |
| commit 4a4ff57ff | ? | Passwords: the edit sheet locks Save and Cancel while a save is pending, and the save-again check removes only the login it made | no | unreviewed |
| commit 6a9e01e89 | ? | WebKit pages block ads and trackers with uBlock Origin Lite's rules | no | unreviewed |
| commit 5e1fe58aa | ? | Window drag: title-bar drags are macOS's own again, and a window dropped on another display stays put | no | unreviewed |
| commit b18165dea | ? | Screen sharing: no page reaches Chrome's own picker without a click | no | unreviewed |
| commit ca40a46a2 | ? | Full screen: the traffic lights hide at rest and show with the menu bar | no | unreviewed |
| commit f3286b4a1 | ? | Engine: Picture in Picture works on YouTube TV; the page's disablePictureInPicture no longer blocks our PiP control or auto PiP | no | unreviewed |
| commit 21b8da76f | ? | Top Apps: sharing between profiles is opt-in, and 0.2.44's merge stops crossing profiles | no | unreviewed |
| commit bcad97a23 | ? | Bookmarks bar: thousands of bookmarks no longer freeze or crash Always mode | no | unreviewed |
| commit cc2969931 | ? | Sync: a file given up on is read again once it opens, so a joining Mac lists the other Mac's profiles | no | unreviewed |
| commit ad88885b3 | ? | Launch timing: wait for the usable probe in the launch test, leave launch_ms-less rows out of launch percentiles | no | unreviewed |
| commit 59c4c1fe8 | ? | AGENTS.md: Bonzai handles maintenance | no | unreviewed |
| commit ec3483704 | ? | Sidebar: a click on a tab in view no longer scrolls the list after a profile page change | no | unreviewed |
| commit 052ab966d | ? | Hover card: Bookmark fits its tile; top strip: drag-to-group is a setting, off by default | no | unreviewed |
| commit 7864f61b4 | ? | Tests: state sync/session/config/app slice runs in 2 s instead of 24 s | no | unreviewed |
| commit f7a731e2e | ? | Tests: prune components and windows/sidebar/omnibox/commands/site state | no | unreviewed |
| commit da4781a2b | ? | Videos: release-0244, the 0.2.44 before and after film | no | unreviewed |
| commit c98e238f9 | ? | Omnibox: arrowing to a suggestion puts its text in the field | no | unreviewed |
| commit 75e6fdb79 | ? | Sidebar: Top Apps tiles skip re-rendering on a profile swipe again | no | unreviewed |
| commit 8521df0d8 | ? | Ratchet: 9 ceilings lowered after 0.2.44's fixes | no | unreviewed |
| commit 7e7780f0a | ? | Ratchet: 0.2.44's feature costs, 19 ceilings raised by reason | no | unreviewed |
| commit 09f230f46 | ? | Videos: Shared Folders film, round 10: icons load before frame 0, Ava's 9:16 tab stays in, shorter turn dip | no | unreviewed |
| commit 7cb529210 | ? | Videos: Shared Folders film, round 9: Ava's pull-out leads the insert, 2x2 9:16 swell, absolute chime floor | no | unreviewed |
| commit 0becb0c06 | ? | Videos: Shared Folders film, round 8: cards morph into rows, Ava keeps her tab, Messages polish | no | unreviewed |
| commit 31e35394d | ? | Videos: Shared Folders film, round 7: macOS Messages hook, cards that become rows, hard-cut lockup | no | unreviewed |
| commit d0adbb3a3 | ? | Videos: Shared Folders film, round 6: the turn lifts from a links panel, strip slot-grow, fuller 9:16 | no | unreviewed |
| commit 7d25a5305 | ? | Videos: Shared Folders film, round 5: readable montage, clean turn and end card, 1.2 s VO gaps | no | unreviewed |
| commit 47866d0ea | ? | Bangs test: wait for the held save instead of a fixed 20 ms | no | unreviewed |
| commit d72129d35 | ? | Videos: fixes-0244n7, the top strip's scroll, closes and split clicks, PiP corners and per-profile Top Apps, before and after | no | unreviewed |
| commit 4a8ff7247 | ? | Videos: Shared Folders launch film, round 1 (16:9, 9:16, no-VO cut) | no | unreviewed |
| commit 46bdc4776 | ? | Nightly 0.2.44-nightly.7: per-profile shared Top Apps, PiP corners, top strip scrolling and split clicks, crash fixes | no | unreviewed |
| commit 843901883 | ? | Prebuilt engine: 38b319abda74 | no | unreviewed |
| commit 9e5b115bc | ? | Crashes: hyphenated dotted words, the green button's submenus, low disk space, removed extensions | no | unreviewed |
| commit 230e92105 | ? | Shared Top Apps: a pinned row moved back into Top Apps places the sibling's tile too | no | unreviewed |
| commit f5eb53bc4 | ? | Shared Top Apps: parked profiles take part, deleted profiles hand off any copy, folders survive a handoff | no | unreviewed |
| commit 789e6f5fa | ? | Prebuilt engine: 2da3ca19a224, and Nightly 0.2.44-nightly.6 | no | unreviewed |
| commit fd6880c18 | ? | CLI control: a service worker starting during an ardia session no longer crashes Ardia | no | unreviewed |
| commit abcaa5465 | ? | Hold incoming links at every launch until JS reports its link policy | no | unreviewed |
| commit 60b7fe129 | ? | Automation: fixes from the Codex review (fail-closed URLs, decide binding, tab targets, download history) | no | unreviewed |
| commit 5ed5554f7 | ? | Automation: download.deciding fires for a download first seen already finished | no | unreviewed |
| commit d62e88af1 | ? | Automation: exact URLs under React Native's URL, and download hooks on the native mover | no | unreviewed |
| commit a446bc816 | ? | Automation: a rewritten new-tab link reuses the engine's prepared contents | no | unreviewed |
| commit a66f89f8d | ? | Address bar providers: keyword modes, global rows, config-file providers | no | unreviewed |
| commit efda06599 | ? | Videos: fixes-0244n4, the sidebar on the right, new-tab links in Little Ardia and Open in Ardia placement, before and after | no | unreviewed |
| commit 35fa05b5d | ? | ardia browse: stable refs, fills that follow a swapped field, a legend of what's shown | no | unreviewed |
| commit 986807179 | ? | ardia browse: fixes from the Codex review of the first three commits | no | unreviewed |
| commit 20e2d4585 | ? | ardia browse: agent-browser's commands on the running Ardia | no | unreviewed |
| commit 0bd273f5a | ? | Videos: fixes-0244n3, one New Tab search box, the emoji picker and names that save on click-away, before and after | no | unreviewed |
| commit 2fbdc23f3 | ? | Review fixes for PR #749, round 3: the last bot findings | no | unreviewed |
| commit 2a10a1a17 | ? | Review fixes for PR #749, round 2: CodeRabbit's findings | no | unreviewed |
| commit 03581d583 | ? | Review fixes for PR #749: shared-folder edge cases, picker polish, share payload naming | no | unreviewed |
| commit 9b464a7cc | ? | Videos: fixes-0244n2, the group box and muted-tab notifications, before and after | no | unreviewed |
| commit 0a71e81db | ? | Notifications: a muted tab or site posts without a sound | no | unreviewed |
| commit 11d14113b | ? | Customize Ardia from files and drive it from the ardia command | no | unreviewed |
| commit 96cbd6b28 | ? | Merge main into fix/peek-inactive-app | no | unreviewed |
| commit 69ee8c7a7 | ? | Videos: fixes-0244n1, before and after for 0.2.44-nightly.1 | no | unreviewed |
| commit 999e3304d | ? | Videos: fixes-0243, before and after for 0.2.43 | no | unreviewed |
| commit 5e3b8e56a | ? | Perf gate: 0.2.42 -> 0.2.43 | no | unreviewed |
| commit 3da8ee501 | ? | Ratchet: 0.2.43's ceilings, 33 raised by reason and 44 lowered | no | unreviewed |
| commit a55758e4c | ? | Engine: Chromium 156.0.8078.79 on Helium 0.20.3 | no | unreviewed |
| commit 1f5e064ba | ? | Videos: fixes-0243n9, clear glass at half strength and one Glass switch, before and after | no | unreviewed |
| commit 717328086 | ? | Videos: fixes-0243n8, the quieter glass, Glass or Classic and ⌘N, before and after | no | unreviewed |
| commit f4b6ac646 | ? | Dashboard: Settings page for the settings_snapshot event | no | unreviewed |
| commit dccdafb4c | ? | Sidebar player: the hover expand runs every frame | no | unreviewed |
| commit 5ac66187b | ? | Videos: fixes-0243n7, the sidebar player and the glass, before and after | no | unreviewed |
| commit 9ae6d382e | ? | Videos: fixes-0243n5, before and after for 0.2.43-nightly.5 | no | unreviewed |
| commit e1a5de250 | ? | Acceptance: picture-in-picture closes the Downloads popover before it clicks Site Controls, and download-navigation closes the one its download opened | no | unreviewed |
| commit 37b0b0bcb | ? | Profile themes: theme-pick tracking goes back to the AU-02 behaviour | no | unreviewed |
| commit 55f814373 | ? | Pinned sync: a pin choice is stamped with an HLC from the sync clock, and ordered against the record's HLC | no | unreviewed |
| commit ad1daaea7 | ? | Updates: the channel-switch test stops its pinned Metro proxy when a Debug copy quits on its own | no | unreviewed |
| commit ea83c355d | ? | Updates: the channel switch is one ChannelSwitch value, and quit waits on its end instead of polling | no | unreviewed |
| commit bce9f5618 | ? | Quit: a quit cancelled while it waits for the updater stays cancelled | no | unreviewed |
| commit de71cad2c | ? | Updates: a channel-switch test runs hidden copies through every switch the five 10-23 fixes were for, against a local feed | no | unreviewed |
| commit cb61d6ee8 | ? | ArdiaWebView: closing a page view is terminal, with or without a tab, and the lifecycle's transitions are its own methods | no | unreviewed |
| commit cd32fa8fe | ? | Native API test: the duplicate module-name check tells registrations apart by class and #if branch, not by file | no | unreviewed |
| commit 4e2afbbc0 | ? | Windows: a JS reload's new ArdiaAppWindows cancels the old runtime's drag preview and left-edge watches, without the end-of-runtime cleanup | no | unreviewed |
| commit 637c4af27 | ? | Settings: which settings were chosen or inferred is its own settingsMeta, and the old-shape settings fixes run once, as session migration 7 | no | unreviewed |
| commit 1b41942ac | ? | ArdiaWebView: its state lives in owned parts, and the tab lifecycle is one phase instead of loose BOOLs | no | unreviewed |
| commit d20e611c0 | ? | Shell events: a sink retires with its module's lifetime, so a URL or notification response that arrives after a JS reload's take-over waits for the new runtime | no | unreviewed |
| commit dc789e7d4 | ? | Sync: a profile's theme adoption changes in one module, settled when the state loads and after each app-scope sync | no | unreviewed |
| commit ede63937c | ? | Sync: the local journal and state checkpoint run through one queue, and quitting waits for it | no | unreviewed |
| commit 716179609 | ? | Shell: ArdiaShell splits into ArdiaAppWindows, ArdiaFocus, ArdiaMenus, ArdiaDialogs and ArdiaDocuments, each owning its own setup and teardown | no | unreviewed |
| commit 0c25b4f46 | ? | Sync: the settings repair runs when the saved state loads, and Sync Now's password read is a cycle option | no | unreviewed |
| commit 2c6e9fd96 | ? | Sidebar drag: a drag's state is one DragSession made at begin and dropped at reset, instead of seventeen controller fields reset by hand | no | unreviewed |
| commit 692ae58ff | ? | Sidebar drag: a node harness drives the real DragController, and each targeting zone is recorded as a golden trace | no | unreviewed |
| commit 25ca077d6 | ? | Pins: a tab's place in the pinned area is one TabPin instead of pinned, pinnedAsRow and tileFolder | no | unreviewed |
| commit 8fb0b5c2a | ? | WebKit: WebKitHub splits into stores, transfers, permissions and external apps, with one state per store | no | unreviewed |
| commit 8c2f4d958 | ? | Favicons: a lookup's answer is checked against the page's writes while it is in flight, not against the cached entry, and pruning outdates it | no | unreviewed |
| commit e3525f46d | ? | Sync: two saved logins whose realm and username are canonically equivalent count as one again, the profile's first | no | unreviewed |
| commit b0d62beba | ? | Engine: os_crypt's decrypt paths zero their plaintext temporaries before they're freed | no | unreviewed |
| commit 2e7fa49ab | ? | perfProbe: in a Debug build it counts commits through React DevTools' own hook | no | unreviewed |
| commit 2af8aa341 | ? | Sync: saved passwords are read through the engine's ac_passwords_logins, settled once by one deadline, and only a real list reaches the adapter | no | unreviewed |
| commit ce8130848 | ? | ArdiaCore: page views get ArdiaCore's own delegate, which reports scroll and overscroll acks typed, and ArdiaCoreWindow names Chrome's window classes | no | unreviewed |
| commit 29fc496f7 | ? | Tabs: a tab's page is one TabPage union instead of five loose fields | no | unreviewed |
| commit 08470223d | ? | Acceptance: frozen freezes a background tab it just showed, so Chrome's own tab freezing hasn't frozen it first | no | unreviewed |
| commit c13275eb9 | ? | Sidebar hover card: its state is one card record, one owner row and a named timer table, with a test per fix it carries | no | unreviewed |
| commit ca56d4063 | ? | WebKit: a WebKit tab keeps its page across a JS reload, and acceptance checks WebKit tabs and the launch tab | no | unreviewed |
| commit 1bac40a4d | ? | History: one view per engine profile, so profiles that share data read the same list without a copy | no | unreviewed |
| commit 355a6a39d | ? | Sidebar page: one pure pageLayout decides whether the tiles stay fixed, the dock is capped and New Tab docks | no | unreviewed |
| commit 8a4051773 | ? | Favicons: each page's icon carries a revision, so a lookup writes only where nothing newer landed, and waiting rows re-check the pages that changed | no | unreviewed |
| commit fffb83a50 | ? | Shortcuts: JS resolves every menu binding once and the menu bar only applies them | no | unreviewed |
| commit 3aca04c90 | ? | Import: the import flow is one store in state/import whose step carries its own data | no | unreviewed |
| commit fb3842f38 | ? | Shell: ArdiaApp splits into ArdiaUpdater, ArdiaNotifications, ArdiaScripting and a Debug-only ArdiaDev, and their bindings live in platform | no | unreviewed |
| commit 02067a0c1 | ? | Transient UI: one table in state/app/transientUi.ts says which open surfaces hold the floating sidebar, the auto-hidden toolbar and the hover card | no | unreviewed |
| commit c7aee9260 | ? | Import: the done step goes back to what was committed before 6842782a, keeping only the profile-order fix | no | unreviewed |
| commit 6842782ae | ? | Bookmarks: a profile's bookmark roots come from its engine profile, so profiles that share data share one tree | no | unreviewed |
| commit 4f282a53c | ? | Import: a fixture-backed harness drives the import window through every flow | no | unreviewed |
| commit a0b884711 | ? | ArdiaCore: the podspec names the engine headers relative to the pod, so Podfile.lock is the same in every checkout | no | unreviewed |
| commit 0b8bac9ce | ? | ArdiaCore modules: each domain is written once, in its CallTable, and the module name, event channel and call function come from it | no | unreviewed |
| commit 1de6e430e | ? | Menus: the menu bar's titles and default keys come from the command catalog, generated into CommandTable.swift and the BrowserCommand union | no | unreviewed |
| commit 81e418265 | ? | WebKit: remembered permissions, zoom and external-app allowances are keyed by a typed SiteKey, not joined strings | no | unreviewed |
| commit 4d8d5adfa | ? | Top strip: stripEntries returns structured entries, and the sidebar's selectors stop joining ids into strings | no | unreviewed |
| commit d40794de3 | ? | Icons: the "symbol:" custom-icon format is built and read in lib/customIcon.ts | no | unreviewed |
| commit 9bb868959 | ? | Sidebar hover: the React hooks live in components/sidebar/hoverController.ts, the controller stays in state | no | unreviewed |
| commit 337c6b806 | ? | Dev input: one SyntheticInput helper builds the key events and flips window points for the dev functions | no | unreviewed |
| commit aa36b110a | ? | Sync: the pinned-area adapters share home-first window order, the remote-unpin check and the parked-pins commit | no | unreviewed |
| commit 52db44b4e | ? | Focus and tab drags: no setters installed at load for the focus senders and the bookmarks-bar drop | no | unreviewed |
| commit 97b4c1e5a | ? | Menus: the omnibox, cast, extension, translate and profile icon menus choose typed values instead of prefix ids cut apart with slice | no | unreviewed |
| commit 4229c32e5 | ? | Sidebar drag: an item's fields follow its kind, and tail keys come from tailKey | no | unreviewed |
| commit 53565dec7 | ? | Release scripts: one appcast parser, one version-to-channel rule, one copy of each test harness piece | no | unreviewed |
| commit edb83aebb | ? | Sidebar: entry keys are built and read through entryKey.ts instead of startsWith and slice(2) | no | unreviewed |
| commit 342e2c490 | ? | WebKit downloads: one phase holds a download's state, and its staging folder crosses the bridge as one path | no | unreviewed |
| commit 67eebb2aa | ? | Tabs: adopt ids are built and read through tabs/adoptIds.ts instead of prefix strings cut apart in each file | no | unreviewed |
| commit 655c24aad | ? | Sidebar: one default width, the live drag width set by a named action, and useSidebarWidth in state | no | unreviewed |
| commit f95c6fd02 | ? | Sync: record-key prefixes and the profile scope name are named once, instead of bare strings and hand-counted slices | no | unreviewed |
| commit 4c34ba6ce | ? | Tabs: newTab and navigate route app URLs and pin hand-offs themselves instead of through setters a component import installs | no | unreviewed |
| commit 3e66c7a65 | ? | Bridge: app logic and English copy leave @ardia/ardiacore for core and state | no | unreviewed |
| commit e6e6dbdf6 | ? | Windows: windows.dev answers only in a test instance, from one name-to-handler table | no | unreviewed |
| commit 88334100a | ? | Tabs: one TabPressArea for every tab surface, and the strip titles a tab like the sidebar | no | unreviewed |
| commit f28fb1f5f | ? | Toasts: the app-wide toast store lives in state/app/toasts.ts, not in splits/actions.ts | no | unreviewed |
| commit d80fc56cd | ? | Menus: choices carry typed values instead of prefix ids cut apart with slice | no | unreviewed |
| commit 7d0aa7189 | ? | Omnibox: the known-TLD check reads the public-suffix list plus six local names, and resolveInput always takes its search template | no | unreviewed |
| commit 5d2009381 | ? | Updates: the leftover sweep stays inside the app's own Sparkle folder, spares the copy that's running, and never waits on lsregister for more than 10 s | no | unreviewed |
| commit 0fa00d61b | ? | Nightly 0.2.43-nightly.4 | no | unreviewed |
| commit 30f1abf2d | ? | Videos: fixes-0243n4, before and after for 0.2.43-nightly.4 | no | unreviewed |
| commit b13d9f794 | ? | Locale: Chrome and extensions follow the Mac's language, as in Chrome and Helium | no | unreviewed |
| commit 1dac7fab2 | ? | Window drag: the window server's own title-bar drag no longer gets a second mover, and Settings saves its frame once a move ends | no | unreviewed |
| commit c1aa97936 | ? | Peek: a plain click on another site's link peeks from Top Apps and pinned tabs | no | unreviewed |
| commit c0011cb28 | ? | Release notes: 0.2.43-nightly.3's film on its page | no | unreviewed |
| commit 826e5b270 | ? | Videos: fixes-0243n3, before and after for 0.2.43-nightly.3 | no | unreviewed |
| commit fe87c0c5d | ? | Dashboard triage: Recheck and Recheck all on the reply queue | no | unreviewed |
| commit 5ee862f53 | ? | Release notes: each release's before-and-after film plays on its page | no | unreviewed |
| commit 6e5749ec0 | ? | Videos: fixes-0243n1 gets the ⌘W scene, filmed on 0.2.43-nightly.2 | no | unreviewed |
| commit 277c8256a | ? | Tab switch: ⌘W no longer flashes a blank page in release builds | no | unreviewed |
| commit acd8ea27a | ? | Videos: fixes-0243n1, before and after for 0.2.43-nightly.1's fixes | no | unreviewed |
| commit c652a3d7c | ? | Sidebar: reload from 210 pt, a sunken address field, and an even Clear divider | no | unreviewed |
| commit 193b45a53 | ? | Little Ardia: expanding mid-redirect no longer strands the tab on about:blank | no | unreviewed |
| commit 27ed657e3 | ? | Ratchet: 0.2.42's ceilings, 10 raised by reason, none lowered | no | unreviewed |
| commit ebe1b4454 | ? | Telemetry: SeaweedFS pinned by digest alone, with its version in the constant's name | no | unreviewed |
| commit 6b9a24ac1 | ? | Infra: every image on its newest release, and a write-only-to-itself ClickHouse sandbox user | no | unreviewed |
| commit 94fb568f7 | ? | Dashboard: answer what needs fixing, and count users with the daily ping's coverage | no | unreviewed |
| commit f8772c8a6 | ? | Sync: drop the crash-recovery hold from 480f3627 | no | unreviewed |
| commit 480f36272 | ? | Sync: after a crash, recently applied changes are applied again before this Mac publishes anything | no | unreviewed |
| commit 295366534 | ? | Downloads: the insecure warning reads in full in the panel | no | unreviewed |
| commit e9999df33 | ? | Import: Dia is one row, and its import brings the open and pinned tabs too | no | unreviewed |
| commit 9840b49f7 | ? | Onboarding: make a custom theme right on "Pick a color" | no | unreviewed |
| commit 78254629c | ? | Onboarding: each browser sets Ardia up its own way and skips what it answers | no | unreviewed |
| commit 16223045f | ? | Sync: each batch goes to its own small journal file, and the full state is saved at most hourly | no | unreviewed |
| commit 01100e5b5 | ? | Address bar: javascript: never navigates, hosts elide from the left, userinfo hidden, ports shown | no | unreviewed |
| commit fb9c3ddcc | ? | Sidebar: tab titles run to the row's edge until you hover | no | unreviewed |
| commit 48b52711a | ? | Address field: hover buttons appear without moving the indicators | no | unreviewed |
| commit ea46ea919 | ? | Merge PR #428: full screen slides the window under the revealed menu bar, with no bar beneath it | no | unreviewed |
| commit 073bc1a05 | ? | Site: a Moving from Arc page at ardia.dev/arc (#455) | no | unreviewed |
| commit b21114d22 | ? | Instructions: after a fix, test that fix and move on | no | unreviewed |
| commit 6ddaaca23 | ? | Ratchet: 0.2.41's ceilings, 27 raised by reason and 66 lowered | no | unreviewed |
| commit 50b803944 | ? | fix(ardiacore): stop RN tracking page presses so page drags can start | no | unreviewed |
| commit 5c330ed3e | ? | Testing doc: hidden-pane, layout-shift and window-toolbar run on a Release app | no | unreviewed |
| commit 6cfc3d49c | ? | ArdiaCore: one private-profile decision, one call policy, one directory-name helper | no | unreviewed |
| commit bc54fed65 | ? | ArdiaCore: one PageEngine protocol, one page-event channel | no | unreviewed |
| commit 799801e6d | ? | Conventions: the frozen suggest spec is exempt from the size cap; tlds.ts loses its comment | no | unreviewed |
| commit eaec88926 | ? | ArdiaCore: the API speaks the app's tab ids, browser ids stay native | no | unreviewed |
| commit fb9f64100 | ? | Onboarding: a narrow step layout for the phone-sized site demo | no | unreviewed |
| commit b9a9e0ec5 | ? | ArdiaCore: one call path, one error model, one event channel per domain module | no | unreviewed |
| commit aae3f8552 | ? | Import window: steps in their own files, a state hook, and values from tokens | no | unreviewed |
| commit 8f34ba4d7 | ? | ArdiaCore pod: no compatibility code for an older engine | no | unreviewed |
| commit 57600c7ed | ? | State: profile looks and sidebar geometry no longer come from components | no | unreviewed |
| commit 7270420d0 | ? | Scripts: extra launch variables merge with the defaults by key | no | unreviewed |
| commit 8bc3770ac | ? | Onboarding and Settings: a setup code from the ardia.dev demo sets Ardia up the same way | no | unreviewed |
| commit b995485d7 | ? | Engine: launch settings come from --ardia-* switches, behind one test gate | no | unreviewed |
| commit b863b8f5a | ? | State: Create Profile and the profile menu stop reaching into components | no | unreviewed |
| commit d94f62e34 | ? | Site: a page per nav item and per release, for search | no | unreviewed |
| commit 7233baf1b | ? | Scripts: a Debug build's code is in Ardia.debug.dylib, so look there for ArdiaLaunchConfig | no | unreviewed |
| commit b973a51e1 | ? | State: sidebar menus, close controls and tile-folder actions move to state/sidebar | no | unreviewed |
| commit ea19c0b11 | ? | Launch environment: the app reads its settings once, through ArdiaLaunchConfig | no | skipped-needs-probe (from results/patches_rows.md) |
| commit 057c82e5a | ? | Conventions check: a closing JSX tag no longer starts a regex, and a layer's own folder maps to its layer | no | unreviewed |
| commit e997be052 | ? | Agent tools: ui-snapshots captures 62 UI states and diffs them pixel by pixel | no | unreviewed |
| commit 1bfa89b49 | ? | Shell: typed calls into ArdiaCore, no compatibility probes | no | unreviewed |
| commit 6b956e535 | ? | ArdiaChromeWindowHost: one file per class instead of a 2,805-line file | no | unreviewed |
| commit d03f05725 | ? | ArdiaLaunchConfig: the launch environment, read once | no | unreviewed |
| commit b79eee152 | ? | ArdiaChromeWindowHost: one file per class (the split landed in 2401f1c5) | no | unreviewed |
| commit 69544778d | ? | Conventions: written down in docs/conventions.md and checked in the browser tests | no | unreviewed |
| commit f2a157fc9 | ? | ArdiaCore pod: app-side classes and files are Ardia<Thing> | no | unreviewed |
| commit 74254aff1 | ? | Context menu: Open Link in Split View opens the link in a split next to the page | no | unreviewed |
| commit ea904f273 | ? | Videos: fixes-0244, before and after for 0.2.41-nightly.4's fixes | no | unreviewed |
| commit 1ff0a5de8 | ? | Release notes: 0.2.41-nightly.4 covers today's fixes as well as Chromium 156 | no | unreviewed |
| commit 8ee2c4add | ? | DRM detection: the WebKit prompt needs playback that tried and failed, and every refusal counts | no | unreviewed |
| commit 4cbfb934c | ? | Sync: a pinned group set to None goes out as Neutral, with None in its own pgc: record | no | unreviewed |
| commit b36743721 | ? | WebKit sign-in carry: nothing lands in an ended private session, and unspecified SameSite stays Lax | no | unreviewed |
| commit 27b121b52 | ? | Shortcuts: hints follow the menu bar as it is now, not as Settings last saw it | no | unreviewed |
| commit 75fea5e90 | ? | Tabs: a tab closed with unload handlers is gone within four seconds, debugger or not | no | unreviewed |
| commit 129a9b3e5 | ? | Pinned groups: a row dragged onto another pinned row keeps its pinned URL | no | unreviewed |
| commit 0cfe4d791 | ? | Sync: pinned group tabs' homes go across Macs under pgh: records | no | unreviewed |
| commit 167970413 | ? | Shortcuts: hints and Settings resolve the same bindings in one place | no | unreviewed |
| commit 5a78946f7 | ? | Engines: "Don't ask again for this site" keeps a site in Chromium for good | no | unreviewed |
| commit ec02cf401 | ? | Launch: the window's first frame is the settled one, with its icons, glass and page colour | no | unreviewed |
| commit acc17272e | ? | Tabs: one close path in the store for ⌘W, ✕ and every bulk close | no | unreviewed |
| commit 0c7706f34 | ? | Pinned groups: their tabs keep a pinned URL, and the tab menu is trimmed toward Arc's | no | unreviewed |
| commit 0723b7276 | ? | Appearance: page scroll bars can be thin overlay bars, even with a mouse | no | unreviewed |
| commit c847e3d1a | ? | DRM detection: the WebKit prompt waits for protected playback that can't start, not a refused capability check | no | unreviewed |
| commit b2c135ce7 | ? | Tabs: the store decides drops, reorders and selection for the sidebar and the top strip | no | unreviewed |
| commit e72f53d29 | ? | Settings: a shortcut you set no longer conflicts with the default it took over | no | unreviewed |
| commit 01465c38a | ? | WebKit pages: the sidebar player finds and controls media the page never adds to the document | no | unreviewed |
| commit 6753a69c1 | ? | Appearance: profile themes follow the app's light or dark, even when they say Light | no | unreviewed |
| commit 615c064ac | ? | Popups: every popup window shows its origin in a strip the page can't cover | no | unreviewed |
| commit 8ad8ab21a | ? | WebKit: a page moving from Chromium can bring its sign-in (developer flag) | no | unreviewed |
| commit 2902b9e53 | ? | Translate: long paragraphs, side-by-side buttons and lines the fast model hands back all get translated | no | unreviewed |
| commit 7f65bcb68 | ? | Toolbar auto-hide: the page fits under the bar once it's shown again | no | unreviewed |
| commit a9a6034ca | ? | Settings: the New Tab button's place is its own setting again | no | unreviewed |
| commit 7ac00320c | ? | Command bar: the floating bars type at the suggestion rows' size | no | unreviewed |
| commit b66d50a9b | ? | Top tab strip: ⌘S slides it away and back, and the card keeps its margins | no | unreviewed |
| commit 8a4073064 | ? | Window sharing: the sharing pill stays with the traffic lights, never outside the window | no | unreviewed |
| commit ec214a1f3 | ? | Settings: the selected tab's glow can be Full, Soft or Off | no | unreviewed |
| commit a86e2d99e | ? | Tabs: closing a tab runs the page's beforeunload, pagehide and unload handlers | no | unreviewed |
| commit faae2c577 | ? | Themes: noise darkens as much as Arc's, so an imported space's grain matches | no | unreviewed |
| commit eb6c63d8f | ? | Tab groups: a None colour with no box, and only the innermost group lights up | no | unreviewed |
| commit 5a325aa90 | ? | Command bar: a picked new tab goes where Add new tabs says | no | unreviewed |
| commit 05fb8aacb | ? | Sidebar: the selected first tab's glow isn't cut off under the address field or fixed pinned tiles | no | unreviewed |
| commit d5b586224 | ? | Sidebar: closing the selected tab leaves the list where it is | no | unreviewed |
| commit 76669d618 | ? | Sidebar: tab titles run to the row's edge unless the row is hovered | no | unreviewed |
| commit 56948fb93 | ? | Sync: the pinned area is one module that owns its adapters' order | no | unreviewed |
| commit 3fe5d45f3 | ? | Top tab strip: the selected pinned tab follows Highlight pinned tabs in their icon's colors | no | unreviewed |
| commit 3b1de139f | ? | Windows: main windows open and close with Little Ardia's motion | no | unreviewed |
| commit 40321d1e1 | ? | Address field: hovering it never moves the indicators | no | unreviewed |
| commit a669904e6 | ? | Card frame: Arc's 10 pt in Arc's layout, Dia's 6 pt on every side in Dia's | no | unreviewed |
| commit c199d8ffd | ? | Site: the page stops at its top and bottom edges instead of bouncing | no | unreviewed |
| commit 8918ebe4a | ? | Private windows: an Incognito heading, a private search field and a sidebar badge | no | unreviewed |
| commit 39ea4e7e7 | ? | Videos: fixes-0243, before and after for 0.2.41-nightly.3's fixes | no | unreviewed |
| commit 3ee247e41 | ? | Telemetry: every copy sends one anonymous "opened today" count a day, sharing on or off | no | unreviewed |
| commit 15a329ff8 | ? | Text fields: a placeholder update during an edit keeps the text in the field's own colour | no | skipped-needs-probe (from results/patches_rows.md) |
| commit c7a96ffe7 | ? | Import: an Arc favorite also in a pinned folder or row comes in as a tile, and onboarding doesn't pin imported sites twice | no | unreviewed |
| commit 69c5405d8 | ? | Videos: fixes-0242, before and after for 0.2.41-nightly.2's fixes | no | unreviewed |
| commit e718293d3 | ? | Engines: WebKit fixes from the second review of a00d2cc4 | no | unreviewed |
| commit 85c958abf | ? | Import: Zen, with its spaces, pinned tabs, folders, Essentials and tab icons | no | unreviewed |
| commit 99c71fce6 | ? | Downloads: the panel hangs from its button, and its blur shows through | no | unreviewed |
| commit f9d73bf2e | ? | Videos: fixes-0241, before and after for 0.2.41-nightly.1's fixes | no | unreviewed |
| commit 38410ab60 | ? | Clear and pin removal: Undo keeps nesting and order (Codex review r2) | no | unreviewed |
| commit 41aec1614 | ? | Links: a refused split opens nothing (Codex review r1 of 1c76000a) | no | unreviewed |
| commit 9c6015f38 | ? | Import: Brave Beta and other release channels, and Chromium 156's encrypted session files (#167) | no | unreviewed |
| commit 1c76000ae | ? | Links: ⌥-click can open a link in split view | no | unreviewed |
| commit 9dc00810b | ? | Docs: the Web Store's "use Chrome" prompt is gone with the Helium engine (#144) | no | unreviewed |
| commit a58eaa382 | ? | Perf: the 0.2.39 to 0.2.40 gate, fast-tracked | no | unreviewed |
| commit 124d4e89e | ? | Ratchet: 0.2.40's ceilings, 35 raised by reason and 6 lowered | no | unreviewed |
| commit 17ca55fee | ? | Window drag: follow the pointer when the window server doesn't take the move | no | unreviewed |
| commit 765130d3c | ? | Text fields: ⌘Z after the command bar closed no longer crashes the app | no | skipped-needs-probe (from results/patches_rows.md) |
| commit 06829f56f | ? | Shortcuts: a ⌘ or ⇧⌘ arrow binding yields to text fields, not only ⌘← and ⌘→ | no | unreviewed |
| commit b104fda9b | ? | Little Ardia: pick its profile, from the bar or the menus, as in Little Arc | no | unreviewed |
| commit 68590468d | ? | Little Ardia: choose the profile from the File and Dock menus | no | unreviewed |
| commit 2a2a3837f | ? | Top Apps: Arc's balanced rows, as a setting | no | unreviewed |
| commit eb3aecf1b | ? | Acceptance: the run goes on only with fake audio output proven | no | unreviewed |
| commit 6c5c856b5 | ? | Acceptance: never reuse an instance whose Chrome plays to the speakers | no | unreviewed |
| commit 2f8b166a5 | ? | Translate: passages one at a time again, each translated once per page | no | unreviewed |
| commit d1edee3cd | ? | Acceptance: automatic PiP checks use fixtures Chrome's auto PiP takes | no | unreviewed |
| commit 12945129b | ? | Acceptance: manual PiP checks open PiP with a real click on Site Controls | no | unreviewed |
| commit ac963c524 | ? | Acceptance: the instance keeps Chrome's audio, and the fixtures play at -60 dBFS | no | unreviewed |
| commit 468d17448 | ? | Arc import: the main sidebar even with a Little Arc open, and GitHub live folders as live folders | no | unreviewed |
| commit 9e44a9be4 | ? | Floating sidebar: it stays out while its menus, hover card, rename or icon picker are in use | no | unreviewed |
| commit 07645475e | ? | Revert "Pinned tiles stay in balanced rows, as in Arc" | no | unreviewed |
| commit 63cb2e2b5 | ? | Live folders: the PR hover card's footer wraps instead of overflowing | no | unreviewed |
| commit 0c7325cfb | ? | Dead keys no longer crash the app (renaming a tab with á or à) | no | skipped-needs-probe (from results/patches_rows.md) |
| commit 75522a0aa | ? | Pinned tiles stay in balanced rows, as in Arc | no | unreviewed |
| commit 2e5ad702f | ? | Zoom: views track the window during the animation too, mounts in one ordered queue | no | skipped-needs-probe (from results/patches_rows.md) |
| commit 2f4aa603b | ? | Zoom: a double-clicked or Window › Zoom window lays out fully again | no | skipped-needs-probe (from results/patches_rows.md) |
| commit 4daf335ca | ? | Sync: back to per-adapter publish-then-apply; order drops the departure rule | no | unreviewed |
| commit a016ec135 | ? | Engine: auto PiP calls a page's handler only where Chrome would; PiP reports its real result; page messages are capped in the renderer and the launch buffer | no | unreviewed |
| commit 267c89036 | ? | Folder tiles: a folder's name is its own record, newest write wins | no | unreviewed |
| commit 9c5e67376 | ? | Engine: page messages carry the sender's origin; Picture in Picture never hands the page a gesture; page messages are size-capped | no | unreviewed |
| commit 428ff32ff | ? | Folder tiles: a folder's name syncs by record timestamps, older builds included | no | unreviewed |
| commit 5aff61bd0 | ? | Engine: the browser checks notification and capture permission; the page script installs once; early page state waits for its view | no | unreviewed |
| commit 8d8ac5934 | ? | Folder tiles: Codex's review of a6475c68 | no | unreviewed |
| commit a6475c686 | ? | Top Apps: folder tiles, several pinned tabs in one tile | no | unreviewed |
| commit f2b053542 | ? | Engine: windows Chrome creates stay out of its session; a closed window selects the Peek's source | no | unreviewed |
| commit d44708530 | ? | Pinned order: older Macs, Recently Closed and live folder anchors | no | unreviewed |
| commit affe17ad8 | ? | Nested groups and import: Codex's review of #38 and #39 | no | unreviewed |
| commit 2c037ac1b | ? | Pinned tabs, groups and live folders: drag them into any order | no | unreviewed |
| commit 5957ee0ad | ? | Peek: preview a link over the page, as in Arc | no | unreviewed |
| commit b835724ab | ? | Nested groups: a group can hold groups, and Arc's folders come back as them | no | unreviewed |
| commit cd700859d | ? | Import: importing again adds nothing twice | no | unreviewed |
| commit ca5c19b0c | ? | Pinned tiles: 6 pt apart after a drag, and no row jitter while reordering | no | unreviewed |
| commit f18cf8c6b | ? | Sidebar peek stays open while the pointer is on the Dock, as in Arc | no | unreviewed |
| commit 906f88a1c | ? | New Tab: no hero field behind the onboarding card | no | unreviewed |
| commit 9c4d87c1f | ? | Acceptance: startup-accept-language and site-data-clear expect Helium's defaults | no | unreviewed |
| commit 77fd50c0b | ? | Dead code: four leftovers nothing reaches | no | unreviewed |
| commit 66e84399c | ? | New tabs no longer flash white before the page paints (GitHub issue #23) | no | unreviewed |
| commit 8bd086c85 | ? | react-native-macos: a mouse touch matches its own down, so JS never gets a null touch | no | skipped-needs-probe (from results/patches_rows.md) |
| commit 21dd2af7a | ? | Content blocker: Helium's list mirror stays off until Codex round 3 clears 5697274d | no | unreviewed |
| commit 5697274d2 | ? | Content blocker: Helium's list mirror back on, hardened after Codex round 2 | no | unreviewed |
| commit e85852f99 | ? | Content blocker: Helium's list mirror off for now; every list updates from its own hosts as in stock uBO | no | unreviewed |
| commit 80698ef38 | ? | Content blocker: only third-party lists go through Helium's mirror, chosen at fetch time, nothing of it stored | no | unreviewed |
| commit bc0dade8a | ? | Content blocker: uBlock Origin's lists update through Helium's list mirror first, their own hosts second | no | unreviewed |
| commit 0d81128f9 | ? | Bangs: the query can't pick the host, ? always wins, Enter waits for the list, a native fetch for the refresh | no | unreviewed |
| commit 0cb7eebc6 | ? | Command bar: !bangs, from Helium's list (Kagi's bangs plus imput's) | no | covered (from results/packages_engine_rest.md) |
| commit 01d0bf2c4 | ? | Content blocker: Helium's uBlock Origin when the engine has it, with each profile's settings moved over first | no | unreviewed |
| commit b79178f57 | ? | shortcuts-test: focus "page" and "devtools" pick the right view; DevTools' own keys | no | unreviewed |
| commit b833d76c1 | ? | Early window: the picture keeps the active tile's shadow, and a JS reload during the handoff keeps the picture | no | unreviewed |
| commit 9b31381e0 | ? | Remove native module functions and methods nothing calls | no | unreviewed |
| commit 3d6898890 | ? | Window drag: a WindowServer drag region for the window's top row, behind ARDIA_SERVER_WINDOW_DRAG (off) | no | unreviewed |
| commit 94ff7cbf9 | ? | Shell: take out two drag-region probes that rode in with the paste fix | no | unreviewed |
| commit 8967654ab | ? | Test instances: a private clipboard, real clicks and timed key presses | no | unreviewed |
| commit 8c5fc4238 | ? | Sidebar: the pinned tiles stay put and the tabs scroll under a fading line, as in Dia | no | unreviewed |
| commit 8994afa31 | ? | Settings: search for any setting from the sidebar | no | unreviewed |
| commit a2ccaef74 | ? | Ratchet: 0.2.39's ceilings, 83 lowered and 23 raised by reason | no | unreviewed |
| commit dac12d6af | ? | Tab list: files and links dropped from other apps open as tabs where they land | no | unreviewed |
| commit 6745d0e09 | ? | Site Controls: extensions line up with the action tiles, whatever their number | no | unreviewed |
| commit f29f2badf | ? | Engine: CRLSet, PKI Metadata and the SSL error assistant update again | no | unreviewed |
| commit 4e4822421 | ? | docs: how to block a compromised certificate in the engine | no | unreviewed |
| commit 16656398a | ? | Engine: distrust the compromised eMudhra intermediates and their root | no | unreviewed |
| commit 6d7277fda | ? | react-native-macos: a container whose children change leaves the ones already in place alone | no | skipped-needs-probe (from results/patches_rows.md) |
| commit c74eafc2f | ? | Profile themes: adoption survives re-enabling and bad files, presets adopt, an applied theme ends it | no | unreviewed |
| commit b78159b77 | ? | Top tab strip: a tab let go just past the last pinned tile pins there instead of landing nowhere; tab-drag and windowing tests fit today's app | no | unreviewed |
| commit 53babf376 | ? | Profile themes: a profile paired on joining takes the synced theme, pth: beats a legacy th, bounded Arc import | no | unreviewed |
| commit 1aa62f361 | ? | Sync shared data: share: waits out damaged files too, and a sharing profile's prof: goes out with its share: | no | covered (from results/ts_sync_rows.md) |
| commit 36b290dad | ? | Pinned tabs: one live page per pin across windows, as in Dia | no | unreviewed |
| commit b6cff9ce5 | ? | Sync shared data: share: is written only when the scope has no record of it, after this session's first pull | no | covered (from results/ts_sync_rows.md) |
| commit 8d71040cf | ? | Profile themes: their own sync record, both of an Arc theme's looks, capped import, tiled noise | no | unreviewed |
| commit 73830768d | ? | New tab can open the command bar (Arc's), and a Move to Pinned shortcut that toggles | no | unreviewed |
| commit e7c77c781 | ? | Sync shared data: a share: record is written once, and a profile whose owner hasn't synced yet waits | no | unreviewed |
| commit a55b31595 | ? | Profiles: Arc-style custom themes (gradient, noise, pass-through blur) and importing a space's theme from Arc | no | unreviewed |
| commit b43d762e8 | ? | Settings and Import windows: their content keeps the window's size, so a window can't open blank | no | unreviewed |
| commit f5156fb49 | ? | Sync: a profile added from another Mac shares the same profile's data there, so Settings › Profiles shows its Shared data row | no | unreviewed |
| commit c7d50186c | ? | Videos: nightly4-fixes, a demo of 0.2.39-nightly.4's fixes | no | unreviewed |
| commit d0730bc4b | ? | New Tab box: site search keeps the text to restore across a tab switch | no | unreviewed |
| commit a3ebfee99 | ? | Command bar: leaving site search no longer closes it | no | skipped-needs-probe (from results/patches_rows.md) |
| commit a6875ce10 | ? | Page script: the scroll listener reads no layout, theme-color media are watched, and its timers are its own | no | unreviewed |
| commit 690e026ee | ? | Scrolling: Battery Saver stays lifted for the whole of an input, and cc's input tail counts from the right frame | no | unreviewed |
| commit 1d892411c | ? | Perf: scroll-frames.mjs measures whether scroll-following content keeps up with the compositor | no | unreviewed |
| commit 1f0d644e5 | ? | Page script: theme sampling on scroll stops forcing style and layout every frame | no | unreviewed |
| commit 1a6d9c77a | ? | Scrolling: full frame rate while scrolling and for a second after input, under the 60 Hz throttle and Battery Saver | no | unreviewed |
| commit ca3ef2835 | ? | Pinned sync: pages publish as in 0.2.38 again | no | unreviewed |
| commit 366671b1c | ? | Command bar: only an explicit close hands typing back to the New Tab box | no | unreviewed |
| commit 23e7838bf | ? | Sync e2e: pinned rows, tiles and groups, an unpin, and a quit and relaunch | no | unreviewed |
| commit 7b334d078 | ? | Revert "Sync: tombstones go only once stable; silent Macs retire and rebase" | no | unreviewed |
| commit 5bada0197 | ? | Sync tests: pinned pairs run the shipped 0.2.38 Mac and late delivery | no | unreviewed |
| commit b9c6a32be | ? | Sync: tombstones go only once stable; silent Macs retire and rebase | no | unreviewed |
| commit 967b53f9d | ? | Sync tests: pinned pairs check names, outcomes and lifecycle steps | no | unreviewed |
| commit 4d30f09c9 | ? | Sync tests: every pair of concurrent pinned-tab edits on two Macs | no | unreviewed |
| commit f3a4e3420 | ? | Pinned sync: five concurrent-edit fixes from a pairwise sweep | no | unreviewed |
| commit f145e191e | ? | Pinned sync: a re-pin takes back the open page; a member copy keeps the group's order | no | unreviewed |
| commit 19a8a33d1 | ? | Pinned sync: a pin synced into a parked group stays in it | no | unreviewed |
| commit fa77e5e0c | ? | Pinned sync: a remote pin key is matched within its profile only | no | unreviewed |
| commit b3a82e83d | ? | Pinned rows sync: a re-pinned open tab keeps its row, a later tile beats a mark in transit | no | unreviewed |
| commit 189817135 | ? | New tab: the old page hides in the same frame the New Tab page appears | no | unreviewed |
| commit 56296f156 | ? | Tab group colour menu: each colour shows its swatch again | no | unreviewed |
| commit ad776a9a1 | ? | Tab groups: renaming works again, also with tabs on top | no | unreviewed |
| commit e45d1357d | ? | Engine: the ardia command reaches cross-origin iframes over the token path | no | unreviewed |
| commit 51610adc3 | ? | Engine: Ardia Scripts resolves each prefix of a load path before collapsing .. | no | unreviewed |
| commit 0e18c7eea | ? | Picture in Picture: the mini player moves itself under the pointer | no | unreviewed |
| commit fd7093318 | ? | ardia scripts: TypeScript userscripts; exec gets pinned() and history() | no | unreviewed |
| commit 90fbc4047 | ? | Command bar: Backspace leaves site search only from an empty field | no | skipped-needs-probe (from results/patches_rows.md) |
| commit c4058202e | ? | Command bar: Tab enters site search during inline completion, Backspace leaves it | no | skipped-needs-probe (from results/patches_rows.md) |
| commit 9b9171e6a | ? | Ratchet: 0.2.38's ceilings for the features it added | no | unreviewed |
| commit 3c344091c | ? | Dashboard: label every metric by source, and fix the review findings | no | unreviewed |
| commit 899d66a81 | ? | Feature lists: a later entry for a feature replaces the earlier one, and switches stay before -- | no | unreviewed |
| commit 961757cb0 | ? | Navigate: an existing tab's navigation is sent once, not again after the re-render | no | unreviewed |
| commit a78a41cb7 | ? | Engine: uBO's content scripts no longer hold a restored page's request at launch | no | unreviewed |
| commit b3a41880f | ? | Launch from a link: the link's page shows in an early Little Ardia window before React Native runs (FCP 519 -> 417 ms) | no | unreviewed |
| commit 45f476122 | ? | Engine: Bluetooth stays quiet while a page merely holds a WebAuthn request (idle browser process 6-7 mW -> 0.3-1.1 mW) | no | unreviewed |
| commit f2f8fb87e | ? | Page veil: lift on a URL the engine sent for the current document, not on any change in the bar | no | unreviewed |
| commit 21fd9b491 | ? | Page veil: the fail-safe waits for the bar to move, and origins come from the engine's GURL | no | unreviewed |
| commit a6f83158b | ? | Page veil: compare canonical origins, re-check after a remount, give focus back, and lift on its own after 2 s | no | unreviewed |
| commit 7fe4675de | ? | Tabs: a page from another origin stays veiled until the bar shows it, and an opener-touched blank tab shows about:blank | no | unreviewed |
| commit 9a43fcec5 | ? | ardia command: close four token-policy bypasses from Codex's review | no | unreviewed |
| commit 102e8598b | ? | engine-build regenerates the offline game page, so game fixes reach the next engine build | no | unreviewed |
| commit ae8878ed5 | ? | ardia command: token clients get what page JS could, plus navigation, input and screenshots | no | unreviewed |
| commit d9b4e1932 | ? | Early window: the shield holds until the real UI has drawn the page's origin, and also catches about:blank | no | unreviewed |
| commit 6be466113 | ? | Early window: a launch tab that leaves the saved origin is hidden until the real UI takes it | no | unreviewed |
| commit 92c7c5a75 | ? | Extensions: Google's malware kill switch works again (Omaha attributes) | no | unreviewed |
| commit 553189150 | ? | 03-ungoogled.py: check a fuzzed patch's hunks landed where they belong | no | unreviewed |
| commit e0c4888df | ? | Content blocker: launch settles without opening uBO's hidden page when nothing is pending (ARDIA_BLOCKER_PAGELESS_SETTLE=off) | no | unreviewed |
| commit 35561cd6a | ? | Content blocker: uBO's edit-inbound-object skips the clone when its query can't match | no | unreviewed |
| commit adee1f038 | ? | Engine: Chromium 155.0.8059.84, official build with ThinLTO and PGO, as Helium ships | no | unreviewed |
| commit f320e6a06 | ? | Launch: the focused window shows natively before React Native starts | no | unreviewed |
| commit 7ee08fb85 | ? | page_script: the web-audio poll slows to 2 s after 10 s of silence (ARDIA_WEB_AUDIO_POLL=fixed) | no | unreviewed |
| commit 391c9e726 | ? | Engine: an opt-in begin-frame warm-up bridge for tab switches (ARDIA_BEGIN_FRAME_BRIDGE=on) | no | unreviewed |
| commit f47b1b9c4 | ? | Engine: Chrome's idle timers wake the browser less | no | unreviewed |
| commit 83183bb92 | ? | Extensions: action badges and icons follow Chrome's events, not a 1.5 s poll | no | unreviewed |
| commit 25c2d1da6 | ? | Memory: compact the JS heap and trim the allocator after tabs close | no | unreviewed |
| commit c55e72fc2 | ? | Kill switches read their environment in Release builds too | no | unreviewed |
| commit 800cb8f9f | ? | ardia command: Codex round 1 fixes; CDP tabs closed before adoption stay closed | no | unreviewed |
| commit 0b9d3aa12 | ? | CLI: fix Codex's review findings and cliapp's reports | no | unreviewed |
| commit b5bcae99c | ? | ardia command: control server, install and upgrade from the app | no | unreviewed |
| commit 53e201f69 | ? | Tab switch: a sidebar click wakes the display link before the tab is shown | no | unreviewed |
| commit df473e4d2 | ? | Perf notes: where tab switch's last few milliseconds go (a cold display link), parked | no | unreviewed |
| commit 4680d2772 | ? | Energy: a neighbouring profile's page sleeps until a swipe or switch is coming | no | unreviewed |
| commit 481b27dbe | ? | Perf notes: what the browser process keeps after tabs close (fragmentation, parked) | no | unreviewed |
| commit 43edb2590 | ? | Content blocker: uBO's version carries our patch level, so its caches refresh when our patches change | no | unreviewed |
| commit 51ac1cda8 | ? | Demo: Ardia's Metal shaders ported to WebGL2, matching the app to ΔE ~0 | no | unreviewed |
| commit d0f2bce85 | ? | Site: the receipts use the measured run (Ardia 0.2.37 against Dia 1.53.0) | no | unreviewed |
| commit d2c5a50b9 | ? | Perf: Ardia 0.2.37 against Dia, Helium and Chrome, first full results | no | unreviewed |
| commit 670433525 | ? | Tab reveal: review fixes (moved tabs, toasts, slow commits, share bar, sad tab) | no | unreviewed |
| commit 5166643f6 | ? | xbench: settled idle windows, per-renderer memory, per-browser env, launchTab | no | unreviewed |
| commit fe70b5410 | ? | xbench: fixed page port, native-bench's page timer, background-only copies | no | unreviewed |
| commit 0670face7 | ? | xbench: Ardia against Dia, Helium and Chrome on the release gate's rows | no | unreviewed |
| commit 3679f3088 | ? | Peek: the left-edge watcher's system-wide pointer monitor runs only while it can fire | no | unreviewed |
| commit 34b0500d4 | ? | Global extension commands: arrow and editing keys are checked by their function-key character | no | unreviewed |
| commit 7b545559a | ? | Peek: the hidden sidebar stays out with the pointer 24 pt off it, and an overshoot to the left still opens it (#11) | no | unreviewed |
| commit b606d6066 | ? | Sidebar: Arc's Clear above the unpinned tabs, with Undo | no | unreviewed |
| commit 42c67ddb6 | ? | Shortcuts review fixes: popup windows, F-key reserved keys, switcher hold | no | unreviewed |
| commit 1f0843885 | ? | Keyboard shortcuts: every listed shortcut can be rebound, and it takes | no | unreviewed |
| commit 7884dcd67 | ? | Release 0.2.37: perf gate against 0.2.36, and the notes' Faster section | no | unreviewed |
| commit e223dadf2 | ? | Sidebar motion: closing a tab costs no extra commit | no | unreviewed |
| commit 60334ff27 | ? | Release 0.2.37: notes cover the full-screen Space swipe fix | no | unreviewed |
| commit db65a30f3 | ? | Hover check: no previews under the sidebar omnibox, overrides in Debug only, leaves inner-first | no | skipped-needs-probe (from results/patches_rows.md) |
| commit c9914fecb | ? | Hover check: leaves before enters, scrolls through the check, enters wait for mouse-up | no | skipped-needs-probe (from results/patches_rows.md) |
| commit 21fb480e2 | ? | Sidebar: hover follows the layout, and tabs animate inside groups | no | skipped-needs-probe (from results/patches_rows.md) |
| commit 074242902 | ? | CONTRIBUTING.md: the owner's standing asks, for outside contributors | no | unreviewed |
| commit fa2b70baa | ? | AppleScript: javascript: URLs need the same consent as execute | no | unreviewed |
| commit b4f65aad2 | ? | Security: the profile gate also covers SSLKEYLOGFILE and chrome://flags | no | unreviewed |
| commit ea8cd157a | ? | Secrets: send them hex-encoded so the JSON parser never copies them | no | unreviewed |
| commit 6bbf6451b | ? | Site data: clear what Chrome's per-site clear clears, partitions included | no | unreviewed |
| commit e27460a5e | ? | Security: gate profile-opening switches in the browser process | no | unreviewed |
| commit 606b9f114 | ? | Releases: a nightly channel beside stable | no | unreviewed |
| commit 301624e30 | ? | Site: a nightly download and nightly notes | no | unreviewed |
| commit c8f4cc46e | ? | Site data: clearing a site removes its Domain= cookies too | no | unreviewed |
| commit 56b347166 | ? | Security: no reauth bypass or remote debugging on the real keychain | no | unreviewed |
| commit 1e9029e8e | ? | AGENTS.md: two release channels, nightly and stable | no | unreviewed |
| commit d65ac4c41 | ? | Import: Open in Chrome Web Store no longer seems to do nothing during onboarding | no | unreviewed |
| commit 73a3a46b9 | ? | History page: a new visit re-renders one row, not every row | no | unreviewed |
| commit aa412d611 | ? | Merge PR #9: dragging the empty sidebar under the tabs moves the window | no | unreviewed |
| commit 31ca24687 | ? | Telemetry: remove PostHog | no | unreviewed |
| commit 76b6b8965 | ? | No comments: native code | no | unreviewed |
| commit 2c27b637e | ? | No comments: TS, JS and web files | no | unreviewed |
| commit 2e6d66f09 | ? | Growth: the 0.2.32 update crash is fixed (166c567e) | no | unreviewed |
| commit 4e5b4072c | ? | Dock: the old tile repair reads tile paths by string alone | no | unreviewed |
| commit d35fd7f24 | ? | Groups: a pinned tab's links keep their group down to the last one | no | unreviewed |
| commit cfe735e01 | ? | Drag to group: a rename keeps Chrome's own pins and moves; groups hit-test where they show | no | unreviewed |
| commit efd75e013 | ? | Drag a tab onto a tab to group them; members leave groups by drag, and Chrome follows | no | unreviewed |
| commit 357789abb | ? | Shaders: delete the AreaLight and EdgeLight views, which nothing shows any more | no | unreviewed |
| commit 0b1db2e39 | ? | Perf helpers lose the nn prefix; docs point at what exists | no | unreviewed |
| commit 34e7df745 | ? | Docs: the spike host is gone | no | unreviewed |
| commit e360995aa | ? | Delete the ArdiaCore spike host: it no longer compiles and nothing runs it | no | unreviewed |
| commit 883932c67 | ? | Cleanup: drop unused locals, props and imports | no | unreviewed |
| commit 6a625209e | ? | Rename Arcadia to Ardia: app, engine and packages | no | skipped-needs-probe (from results/patches_rows.md) |
| commit 9a7fe99d3 | ? | Videos: the film's lines in Arcadia's voice | no | unreviewed |
| commit 52194ad4e | ? | DMG: review fixes for the window's scripts | no | unreviewed |
| commit 7f80918a8 | ? | Rename Netnyahoo to Arcadia across the code | no | skipped-needs-probe (from results/patches_rows.md) |
| commit 520605bba | ? | Engine: launch no longer waits on macOS's policy check (ChromeMain → BrowserMain 92 → 114 ms on 0.2.31, back to CEF's) | no | unreviewed |
| commit 8c1085a40 | ? | Acceptance: pip-window and fullscreen-transition-picture pass on a Mac with a second display, and every run | no | unreviewed |
| commit e37fa5969 | ? | Engine: closing pinned tabs and clearing history in chrome://settings no longer abort the app | no | unreviewed |
| commit 6112445ef | ? | Engine build scripts: plain Chromium's checkout, no CEF steps | no | unreviewed |
| commit 014f2e585 | ? | Engine: plain Chromium 154.0.8037.97, CEF gone from the tree | no | unreviewed |
| commit 74e6035a6 | ? | NNCore's hooks are our own: g_netnyahoo_* in Chrome's code, and our CEF patches are gone | no | unreviewed |
| commit 176a64d80 | ? | Pages with no background show Chrome's white canvas, not the window behind them | no | unreviewed |
| commit 9e0d0cf9b | ? | Command bar: ↑/↓ wrap, ⇧⌦ removes a history row, Space after a site starts its search, and the completion follows Chrome after →, ⌘A, ⌘L and paste | no | unreviewed |
| commit 0411d8ff1 | ? | Typed text: host:port, IDN hosts and Chrome's registry list decide what is a URL | no | unreviewed |
| commit 3d51e4261 | ? | Release notes 0.2.29: the 0.2.17 table, fixes first | no | unreviewed |
| commit 5d2bb9029 | ? | Peek: the panel holds still at the window's edge, and goes away however the pointer leaves | no | unreviewed |
| commit fdc4b463b | ? | Peek: the panel slides away when the pointer leaves; the traffic lights ride in it | no | skipped-needs-probe (from results/patches_rows.md) |
| commit b5264634e | ? | Frame rig: the sidebar slide in Arc's layout; bench switches reach a Release app's JS | no | unreviewed |
| commit b65f55a2a | ? | New Tab prewarm: hidden, and never in Chrome's closed-tab list; the bar's preconnect and prerender removed | no | unreviewed |
| commit e172113b5 | ? | Launch: the focused window's page starts loading before the app's window is up | no | unreviewed |
| commit 4b153a4b9 | ? | agent/train: status shows a batch's Release request as pending while its Debug builds | no | unreviewed |
| commit f03837e79 | ? | audit: staleness tests for the sprint's caches, watchers, narrowing and coalescing | no | unreviewed |
| commit 078c3694e | ? | frame rig: fix a test's last assertion | no | unreviewed |
| commit 96fb0ab03 | ? | Sidebar rows wake only for their own tab: tab, flags, icon and badges off the global store (J3, J4) | no | unreviewed |
| commit db144ef61 | ? | History view: one engine event's changes are one store update (J4) | no | unreviewed |
| commit e401203ea | ? | Store: a flush of page reports is heard together, once (J4) | no | unreviewed |
| commit 85bb8b6f0 | ? | perf: J2 (real Cmd-T) and J4 (real Enter) lab rows in the sprint baseline; native-bench key-log fixes | no | unreviewed |
| commit e88e8e8b5 | ? | render-census: fix 5 (the keystroke's suggestion work) is done | no | unreviewed |
| commit 5020c2028 | ? | suggest: caches check what they keep (Codex review), a tab visited 'now' stays so for any now | no | unreviewed |
| commit dca4bb3ae | ? | fuzzy: a name that lacks a letter or digit the query uses is skipped before any string call (matchActions) | no | unreviewed |
| commit 8def9b0b5 | ? | suggest: a keystroke costs a third of the builtin calls (J2) | no | unreviewed |
| commit dcd3ce1f7 | ? | suggest: a frozen spec, a property test against it, and a per-keystroke bench (J2) | no | unreviewed |
| commit 3ed77f61c | ? | perf: the render census (per-action counts for the four journeys, top offenders, ranked fix list) | no | unreviewed |
| commit 8764cb6ce | ? | perf: the ratchet (ratchet.mjs): ceilings on counts that repeat, a fast local check, a release gate step | no | unreviewed |
| commit 006369997 | ? | Extension popups: openPopup checked on Release builds, and every failure says why | no | unreviewed |
| commit b45e19e2b | ? | Merge PR #4: Secure text fields no longer crash the app when focused or drawn | no | unreviewed |
| commit 17302bd2d | ? | Launch film, round 10: the land frame closes every swipe, the 16:9 peek hides behind the window, a real hop | no | unreviewed |
| commit bed51a969 | ? | Launch film, round 9: every swipe on the same eased curve, a clean 9:16 peek, a fuller end card | no | unreviewed |
| commit c6f220355 | ? | Profile switches no longer slow down with every switch | no | skipped-needs-probe (from results/patches_rows.md) |
| commit 1e47fa21d | ? | Launch film, round 2: the swipe is the film, Big Yahu moves, the score is sampled | no | unreviewed |
| commit 3597b88fc | ? | Acceptance: the New Tab launch checks run without a page first; chrome-data-test's cases move in | no | unreviewed |
| commit eabbeeb81 | ? | Builds: one quiet command, in parallel; the xcodebuild lock is per derived data | no | unreviewed |
| commit a6b22a274 | ? | App builds run in parallel: no build phase writes a file another build reads | no | unreviewed |
| commit d2b76d745 | ? | Acceptance: a kept instance, checks with their dependencies, one line per check | no | unreviewed |
| commit f12681307 | ? | Release smoke: carryover.mjs launches and drives its builds through scripts/lib/instance.mjs | no | unreviewed |
| commit 3a413cd9f | ? | Test tooling: hover-shift, zoom-scroll, profile-swipe and chrome-data tests on scripts/lib/instance.mjs | no | unreviewed |
| commit 81b11c787 | ? | Test tooling: one module for hidden test instances (scripts/lib/instance.mjs) and scripts/agent/nn | no | unreviewed |
| commit 1c216d62e | ? | Focus: one owner per fact; test instances take production's focus path | no | unreviewed |
| commit 89718e361 | ? | Sidebar reveal: one scroll a frame, to the row's place worked out from the store | no | unreviewed |
| commit 899543825 | ? | Page full screen never pops the video out: one rule for when the user left a page, one place that acts on it | no | unreviewed |
| commit 50f1b719f | ? | Autofill: Chrome's offers to save or update an address or card show again (NNCore) | no | unreviewed |
| commit 940ca96a4 | ? | NNCore: who is in front, three ways kept apart (Meet in a split, hidden pages, background windows, extension focus, quiet commands) | no | unreviewed |
| commit 0e8e2aafe | ? | Page full screen on NNCore: the right tab, the window's macOS full screen, and an end when the app hides the page | no | unreviewed |
| commit 9970964f7 | ? | Research: remove the chrome-hosted-window spike scripts | no | unreviewed |
| commit 47910c3dd | ? | packages/import: a README map (readers per source and kind, data flow, secrets, fixtures, hooks) and the cookie/autofill e2e harness | no | unreviewed |
| commit da1cb8f6f | ? | Meet pops out from a switch to the New Tab page; Chrome's brand in client hints; NETNYAHOO_TRACE_PIP | no | unreviewed |
| commit e960e22e6 | ? | Auto Picture in Picture: a Meet call pops out its own window on a tab switch, as in Dia | no | unreviewed |
| commit ac6982e40 | ? | NNCore: automatic Picture in Picture is the app's only, so a Meet call pops out again | no | unreviewed |
| commit 43dac896e | ? | Cookie import: review fixes | no | unreviewed |
| commit 7c271085d | ? | Import cookies (stay signed in), addresses and cards, and offer the source's extensions | no | unreviewed |
| commit 8f95cb7b4 | ? | Release checks quit only their own instance, never another copy of the same build | no | unreviewed |
| commit 1c82a5aa1 | ? | Native benchmark: launch → window shown with its content, as for new windows | no | unreviewed |
| commit 53ed19ca1 | ? | A page without a background shows the app's card once, as on 0.2.21 | no | unreviewed |
| commit 33732afde | ? | NNCore: a tab moved to another window keeps its theme colour | no | unreviewed |
| commit f79984cd2 | ? | NNCore: a deleted profile's folder goes, and nothing loads the profile back | no | unreviewed |
| commit c7ebd6004 | ? | React Native's timers run on the display link in a visible app: requestAnimationFrame at the display rate, not ~1000 a second | no | skipped-needs-probe (from results/patches_rows.md) |
| commit ebde61875 | ? | A tab moved to a new window never loses its page: the window's React content keeps its size, and a view that goes parks its live tab | no | unreviewed |
| commit 568193480 | ? | Windows: a window closed when its last tab moves out leaves the screen before its page does | no | unreviewed |
| commit 3d6240228 | ? | Toolbar re-renders only for what it shows, not on every progress report | no | unreviewed |
| commit c8bc5eb3b | ? | NNCore acceptance: checks for the extension batch (B7-B12), no Web Store needed | no | unreviewed |
| commit 5da0ad264 | ? | NNCore: hidden test instances crash without macOS's dialog; a bad data dir stops cleanly; Cocoa args stay off Chrome's command line | no | unreviewed |
| commit 3e8c73938 | ? | NNCore: the CEF behaviour the cutover still lacked (sad tab after Reload, chrome://crash, downloads, DevTools, media) | no | unreviewed |
| commit 90ff630c0 | ? | NNCore: a window never gets a dead profile; the host's own pages stay out of history; acceptance for the release blockers | no | unreviewed |
| commit 4b0d06971 | ? | NNCore: NNNativeMessaging as real files, and the docs' last paths into packages/cef | no | unreviewed |
| commit 0f4a95be9 | ? | Test instances keep their defaults, keychain items and update checks in their data dir | no | unreviewed |
| commit 364f5f7ef | ? | expo-modules-core: prepare the JS runtime on the JS thread only | no | skipped-needs-probe (from results/patches_rows.md) |
| commit 8f1074f16 | ? | The fold: apps/browser/macos builds the app on NNCore | no | unreviewed |
| commit 09fe90cc6 | ? | NNCore: Chrome's strings say Netnyahoo, the full password prompt, session cookies kept, test Cast and Bluetooth | no | unreviewed |
| commit 9f09fbf3c | ? | NNCore acceptance: extension-configure proves what the app's settings pass to configure | no | unreviewed |
| commit fa70cfc84 | ? | Smoke test: a page that stops responding is reported | no | unreviewed |
| commit a040f4eeb | ? | Drag cards don't capture the page on CEF: a captured tab stopped reporting hangs | no | unreviewed |
| commit 2942fbd52 | ? | NNCore: Personal is always the Default profile; capturePicture, the app's share picker, document PiP; 9 more checks | no | unreviewed |
| commit 74007a692 | ? | NNCore: devToolsCall attaches only while calls are pending | no | unreviewed |
| commit 5959a93a0 | ? | Engine: extension fetches stop saying "Origin: null" | no | unreviewed |
| commit 275483df0 | ? | NNCore: screen-share grants, DevTools calls, PiP state, paste, tracing, no ~/Applications | no | unreviewed |
| commit bcb8fe71f | ? | NNCore stage 2: Chrome's services and surfaces behind the packages/cef API | no | unreviewed |
| commit 3f1c5a22a | ? | NNCore: tab restore and duplicate, device choosers, context-menu search replacement, review fixes | no | unreviewed |
| commit b95c51444 | ? | NNCore stage 2: per-tab features and UI seams (items 0–9, A0) | no | unreviewed |
| commit 7eb58aa5a | ? | Live tabs: a group Chrome moves stays a group; sidebar-only group edits reach Chrome | no | unreviewed |
| commit 01a6f1a8d | ? | Engine patches: one concern per patch, in a series, with a check that it reproduces the tree | no | unreviewed |
| commit 0999110b7 | ? | NNCore: start React Native when Chromium's loop first goes idle | no | unreviewed |
| commit f0e266f00 | ? | NNCore: live tab strips as transactions, the engine's C exports, review fixes | no | unreviewed |
| commit 4b8f7c205 | ? | NNCore stage 1: Codex review fixes (quit phases, re-entrancy, renderer lifetimes, AppController stand-in) | no | unreviewed |
| commit 211c3d72e | ? | Growth: ClickHouse open-files fix deployed | no | unreviewed |
| commit 6adab2140 | ? | Remove exports nothing uses | no | unreviewed |
| commit 2c414456c | ? | Tests: keep the 82 cases that guard data, privacy and shipped regressions | no | unreviewed |
| commit 816e5c76b | ? | Collapsed groups don't mount their tabs; long sidebars mount a chunk per frame | no | unreviewed |
| commit 40afc6941 | ? | Run profile settles natively and cancel stale interruptions | no | unreviewed |
| commit 99f6045f0 | ? | Site: keep the poster when the Big Yahu model fails to load | no | unreviewed |
| commit e1945415b | ? | Recover sidebar profile swipes from out-of-bounds renderer hits | no | unreviewed |
| commit b0b472d57 | ? | Cancel deferred profile animation when a new swipe starts | no | unreviewed |
| commit f0c222558 | ? | Count installs: the update feed moves to netnyahoo.com/appcast.xml | no | unreviewed |
| commit b424d9233 | ? | Recognize profile swipes independently of event retargeting | no | unreviewed |
| commit 1384e4a5a | ? | AGENTS.md: fix errors and crashes without waiting to be asked | no | unreviewed |
| commit 887b8e4ee | ? | Growth log: support button fix shipped | no | unreviewed |
| commit b31ad2640 | ? | AGENTS.md: the owner's standing asks from this week | no | unreviewed |
| commit b54f49a79 | ? | Fix profile swipe recognition and stale window routing | no | unreviewed |
| commit f94fc56b4 | ? | Extensions: private windows show only what runs privately; removal deletes no folders; bad locales no longer crash | no | unreviewed |
| commit b8834e004 | ? | Fix a crash while switching theme or appearance: DevTools replies went to the wrong page's call | no | unreviewed |
| commit f2c0e2512 | ? | Cut the comments to the ones that prevent bugs | no | unreviewed |
| commit 1890779b5 | ? | Shortcuts: ⌘1–⌘9 wherever the focus is, and Chrome's keys beside Dia's | no | unreviewed |
| commit 0e096ba90 | ? | Crash-report ask: the card fits its copy, so the buttons get their bottom padding | no | unreviewed |
| commit d87979027 | ? | Profile switching: no empty or blank frames, and continuous swipes keep working | no | unreviewed |
| commit 65c7ebf7e | ? | Opt-in telemetry: crash reports, errors and coarse usage, off by default | no | unreviewed |
| commit 2471aecc4 | ? | Store ids get a random part, so two Macs never make the same one | no | unreviewed |
| commit 43c1cd277 | ? | Sync core: recovery phrase, sealed files in a folder, and the merge | no | unreviewed |
| commit 16444bb3f | ? | docs: eight of the nine user-check rows verified headless; what each still needs | no | unreviewed |
| commit f7d9e521c | ? | docs: Chrome-hosted windows phase 3a results, IME and commands, ledger | no | unreviewed |
| commit 37320b03b | ? | docs: Chrome-hosted windows phase 2 results, checklist and ledger | no | unreviewed |
| commit 794f2f06e | ? | Address bar: typing is never lost or reordered by inline autocomplete | no | unreviewed |
| commit 3059229c7 | ? | Release skill: the whole release flow, with a smoke test | no | unreviewed |
| commit 705130ad3 | ? | Launch video: "Full immunity.", the sidebar address bar, stable type | no | unreviewed |
| commit e94c4170c | ? | Menus: fix the crash on every menu command (⌘T, ⌘W…) | no | unreviewed |
| commit bd9e2e69c | ? | Import: Helium, Dia, Safari direct; Full Disk Access for Chrome and Brave | no | unreviewed |
