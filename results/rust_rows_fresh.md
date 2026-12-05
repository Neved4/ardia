# rust_rows_fresh results

Branch: work/rust_rows_fresh (worktree w-rust_rows_fresh). Scope: unreviewed inventory rows whose commit touches crates/ or packages/core-rs/crates/, minus rows another worker's results file claims. 262 candidates; 24 claimed-by others; 238 unclaimed; 5 unresolved refs.

## Claimed by other workers (not decided here)

| Commit | claimed-by (results file) |
|---|---|
| 0c7c679dc | results/ts_rows_fresh.md |
| 17c57c4a1 | results/apps_rows_two.md results/ts_sync_rows.md |
| 1903eb8f4 | results/ts_rows_fresh.md |
| 2b1e2a977 | results/apps_rows_two.md results/ts_rows_fresh.md |
| 322eb6975 | results/apps_rows_two.md |
| 45b773509 | results/ts_rows_fresh.md |
| 60e21f53c | results/rust_state_theme.md |
| 71ba8d166 | results/ts_rows_fresh.md |
| 7624af095 | results/packages_engine_rest.md results/rust_app_core.md results/rust_state_theme.md results/ts_sync_rows.md |
| 77f36e577 | results/apps_rows_two.md |
| 843df450a | results/apps_rows_two.md results/rust_state_theme.md results/ts_rows_fresh.md |
| 960ff05fe | results/ts_rows_fresh.md |
| 9feba75e6 | results/apps_rows_two.md results/ts_logic_packages.md results/ts_rows_fresh.md results/ts_sync_rows.md |
| b433191ec | results/apps_rows_two.md results/ts_logic_packages.md |
| b59b63c8e | results/apps_rows_two.md |
| b5b2be243 | results/apps_rows_two.md results/ts_logic_packages.md results/ts_rows_fresh.md results/ts_sync_rows.md |
| c28afdf1f | results/apps_all.md results/apps_logic_rest.md results/apps_rows_two.md results/ts_logic_packages.md results/ts_sync_rows.md |
| d6083287d | results/apps_rows_two.md results/ts_logic_packages.md results/ts_rows_fresh.md |
| d8f45d2a6 | results/apps_rows_two.md |
| db38a1aef | results/apps_rows_two.md results/ts_rows_fresh.md |
| e49e2c704 | results/ts_rows_fresh.md |
| e7eb01ea0 | results/ts_rows_fresh.md |
| ee3123de5 | results/ts_rows_fresh.md |
| ff605b649 | results/ts_rows_fresh.md |

## Unresolved refs

| Ref | State | Evidence |
|---|---|---|
| 2ddcf5d44 (PR #2476) | no-runnable-surface | git fetch origin, then git cat-file -t: not a valid object; not in origin refs. Windows PR, no cargo surface on this host. |
| 3ed608889 (PR #2639) | no-runnable-surface | same git evidence; Windows PR |
| 3f2dd7ef6 (PR #2444) | no-runnable-surface | same git evidence; Windows PR |
| 4072410c5 (PR #2178) | no-runnable-surface | same git evidence; Windows PR |
| 88a136d87 (PR #2617) | no-runnable-surface | same git evidence; Windows PR |

## Unclaimed rows (238), state pending

| Commit | Subject | State | Probe evidence |
|---|---|---|---|
| 0220ca35b | Send bookmark sync key changes to Chromium in place (#6174) | pending | - |
| 02c4f805a | Remove loading flashes and unwanted motion in GPUI browser chrome (#5999) | pending | - |
| 055ef96ba | Let the auto-hidden sidebar be resized while it peeks out (#6251) | pending | - |
| 06d9d676f | GPUI file reads: open once, check the opened file, read it with a bound (#5734) | pending | - |
| 07ad22947 | GPUI control socket: extensions.*: list, setEnabled, setPinned, reload, uninstall (asks fi | pending | - |
| 0a2a37652 | GPUI: show plugin toolbar items in the sidebar address field (#5977) | pending | - |
| 0abf9338f | GPUI sidebar: a one-colour logo is drawn white on its selected tile without glass (#5222) | pending | - |
| 0b7cfd1a0 | GPUI control socket: sites.*: origins, get, set, reset, clearData, adBlocker, allowAds, bl | pending | - |
| 0c5e5dd8c | GPUI accessibility: Reduce Motion stills the sidebar rows, pill, scope pulse, player and a | pending | - |
| 0ca316cb1 | GPUI WebKit tabs: events queued by a replaced page are dropped, and a popup from another p | pending | - |
| 0d02d2912 | GPUI menu bar: checkmarks, greyed items, live titles, Bookmarks/Extensions/History lists ( | pending | - |
| 0d471d0c0 | GPUI launch: the first window no longer waits on the calendar or the Dock icon (#5459) | pending | - |
| 0d8209777 | GPUI app: closing a tab or window clears everything the bridge kept for it | pending | - |
| 0e9a3d151 | GPUI WebKit: a closed page ends at once, and its window lets go of its view even while the | pending | - |
| 1000c6a83 | Capture: release the drag before the replacement frame is drawn | pending | - |
| 1121c2b89 | Keep sidebar Split View drags aligned with the visible row (#6006) | pending | - |
| 116e8ad25 | Fix recurring GPUI CI test flakes and --touched CI fallback empty --crates guard (#6095) | pending | - |
| 130f442e8 | Off-screen tabs: the cleanup confirms closes and retries; requests reserve their hidden wi | pending | - |
| 14b5629c9 | GPUI menu bar: Edit › Find with Settings in front goes to the Settings search (#5568) | pending | - |
| 157db421e | Capture blocks: invalidate selection when a ready frame is replaced | pending | - |
| 16aba2112 | GPUI: add deterministic visual/layout/contrast/hover and adversarial importer invariant su | pending | - |
| 18fe53281 | GPUI macOS App Icon picker: fix switch crash, default icon preview, and hover lag (#6073) | pending | - |
| 190c1418f | Sync: password writes check and write in one step inside the password store; cold profile  | pending | - |
| 19f4890dd | GPUI tab switcher: ⌃ release, Esc, Return and the arrows work from a focused page or field | pending | - |
| 1a7878cdc | GPUI: recover unmaterialized tabs on reload and soften active glass tile ring (#6111) | pending | - |
| 1d381b14c | GPUI WebKit: file upload fields open a file panel again (#5658) | pending | - |
| 1fae626a5 | GPUI Linux and Windows: the first-start backup refusal dialog, drawn by GPUI (#5565) | pending | - |
| 2017cc381 | GPUI swipe back: take the page's swipes from Chromium, unclip the capsule's shadow (#5220) | pending | - |
| 2062cedb6 | Keep incoming and delayed page links in their intended profile (#6032) | pending | - |
| 20ccf2891 | GPUI WebKit: wire PiP return-to-tab, smooth return animation, and autoplay-next PiP (#5932 | pending | - |
| 22b7048d7 | Sidebar: a tab dragged under the last pinned group becomes a pinned row after it (#5348) ( | pending | - |
| 230b889bc | Control socket: DevTools closes, control statuses and finished downloads survive a full en | pending | - |
| 23fb54552 | Rust core: sync vault format and recovery phrase in packages/core-rs, proven against the s | pending | - |
| 24e28e93a | GPUI Linux/Windows: the app as an engine-loaded library (ArdiaApp entry points, hosted boo | pending | - |
| 261bb585c | GPUI bookmarks: fix non-quiescing Chromium sync loop and offload large tree work (#6102) | pending | - |
| 2629da874 | Auto-hide toolbar collapses on its own frames after a scroll down (#6437) | pending | - |
| 2a21252dd | Prune unused Chromium engine patches (#6125) | pending | - |
| 2a2f4fe52 | GPUI telemetry: send the recent built-in pages with native crashes (#5278) | pending | - |
| 2a7e20685 | GPUI Add Site: offer a site's subdomains when the extension asks only for those (#5640) | pending | - |
| 2beb66c36 | Mac: drag the blank page header to move zero-frame windows (#5961) | pending | - |
| 2f30c75ff | Activate Little Ardia from its global shortcut (#5959) | pending | - |
| 312057eb8 | Horizontal tab strip: fix phantom scroll and add live drag reorder, group, and split (#592 | pending | - |
| 32023043f | Keep a meeting tab ungrouped until it has company (#5958) | pending | - |
| 32869801a | Rust core: build the sync core inside Chromium's Linux build with BoringSSL and pass the s | pending | - |
| 329be6dd7 | GPUI WebKit: a page's waiting pop-up decision is answered when it closes, and a closed or  | pending | - |
| 36dbc9fc5 | GPUI profiles: each notch of a horizontal mouse wheel turns one profile page (#5629) | pending | - |
| 3767d9ab4 | GPUI: native messaging hosts for password-manager apps (#5269) | pending | - |
| 37b3debd6 | GPUI port: app runtime, sync, WebKit, plugins and the menu bridge | pending | - |
| 387f3e18c | GPUI hover sidebar: custom theme colours paint as sRGB, like the docked sidebar (#5663) | pending | - |
| 3bcf3c437 | GPUI: make window frame edges draggable in browser and Little Ardia windows (#6204) | pending | - |
| 3bec87238 | GPUI WebKit: fix paused-video click swallowing, fullscreen shortcuts, and 1-click app retu | pending | - |
| 3ca633eb1 | GPUI Sleep Tab: record which protection kept a menu sleep awake (#5279) | pending | - |
| 3e3329d20 | Little Ardia: focus the main window after promotion (#6188) | pending | - |
| 3e5bb000d | GPUI downloads: show newest downloads first in the popover and page (#5908) | pending | - |
| 3f6edd882 | GPUI control socket: sharedFolders.list | pending | - |
| 3f720b1f8 | GPUI Peek: the revealed auto-hide sidebar draws above an open Peek (#5426) | pending | - |
| 400197d02 | Sidebar: page Spaces with unmodified mouse side buttons (#6189) | pending | - |
| 40046ff47 | GPUI: plugin afterUpdate commands, old ardia install adoption, legacy official approvals,  | pending | - |
| 40b41a9c2 | Synced open tabs: one Mac's clean-up no longer wipes a profile's tabs on another Mac (#650 | pending | - |
| 43c1c06ee | GPUI sidebar: a tab dragged in the auto-hidden sidebar stays a sidebar drag (#5429) | pending | - |
| 43eb74468 | GPUI: a tab Chromium selects by itself is selected in the sidebar (#5283) | pending | - |
| 46cb48cf8 | ardia-profile: a period change and a start on the same clock reading no longer tie (#5827) | pending | - |
| 47cee0924 | GPUI: Picture in Picture activation hand-back and focus past the PiP (#5344) | pending | - |
| 496d87d0a | Telemetry: a renderer crash keeps the consent of the moment it happened (regression test)  | pending | - |
| 49d39516f | GPUI control socket: favicons.get from the profile's icon database | pending | - |
| 4a06dd84c | GPUI WebKit tabs: an event from a page that is no longer the tab's WebKit page is refused, | pending | - |
| 4a9513c48 | GPUI control socket: history.*: search with per-connection handles, remove, clear | pending | - |
| 4ac4bc60a | GPUI sidebar: a hover card or calendar preview stays while the pointer heads for it (#5352 | pending | - |
| 4bce425a1 | GPUI sidebar: a sleeping tab wakes only when the pointer moves onto its row | pending | - |
| 4c04145be | GPUI selection search bar: a scroll over it hides it (#5257) | pending | - |
| 4f37bb38d | GPUI Tab Switcher: page pictures, wheel scrolling, close-row key, release under a menu (#5 | pending | - |
| 5351d71f8 | GPUI launch queue: a queued link stays queued until the running Ardia takes it (#5068) | pending | - |
| 54f5db9a4 | GPUI Peek: ⌘W with a Peek open closes only the Peek (#5550) | pending | - |
| 565345acb | Fix GPUI history swipes, sidebar media, and Tab Switcher settings (#6030) | pending | - |
| 57162f7c6 | GPUI menus: ⌃Tab and the other hidden menu shortcuts fire again (#5253) | pending | - |
| 5745f15e5 | GPUI sidebar: remove strike-through lines on unloaded tabs, keep dimmed title (#5861) | pending | - |
| 574b64db6 | sync store: keep the old key while sealed legacy parts remain, keep unread legacy copies,  | pending | - |
| 57d7e2cc1 | GPUI: match a page's new tab to the clicked link; blocked links open behind; Hide Element  | pending | - |
| 5801a340e | GPUI: tear tabs off into a new window, hand parked pins on at close (#5284) | pending | - |
| 5877425a3 | GPUI engine API v2: one C ABI for Linux and Windows (#5105) | pending | - |
| 5aa35468e | GPUI sync: a long sync error wraps under the Sync group (#5226) | pending | - |
| 5b044d671 | Scale gate: real trackpad profile swipes, and timer-driven redraws are watched (#5680) | pending | - |
| 5c13e65ac | GPUI: eliminate search-bar hover flicker on overlay dismissal and add global flicker catch | pending | - |
| 5c53833ec | GPUI Tab Switcher: a switcher bound to ⌥› stays up while ⌥ is held and commits on release  | pending | - |
| 5d30e2eb1 | GPUI Little Ardia: a tab a page opens just before Expand follows the page into Ardia (#565 | pending | - |
| 5dc143339 | GPUI control socket: spaces.list and tabGroups.list | pending | - |
| 5ee1e2c5f | GPUI command bar: sidebar and address-field swipes go through the New Tab command bar (#52 | pending | - |
| 6104df5c4 | GPUI systemic audit: adjacent Escape/routing/control/timer fixes and deterministic invaria | pending | - |
| 6108bb70c | Preserve bookmark data during sync recovery (#6217) | pending | - |
| 612fbe511 | Fix GPUI Escape in WebKit Little Ardia/Peek and ardia://extensions/shortcuts (#6013) | pending | - |
| 61c7306c5 | GPUI sidebar: Back and Forward in the sidebar header open their history menu on right-clic | pending | - |
| 62ab935a5 | GPUI sync and launch queue: settings commit only themselves and answer when they land, Sto | pending | - |
| 63e077270 | Keep Chromium sign-ins when inactive WebKit data disappears (#5964) | pending | - |
| 6444a2226 | GPUI: a WebKit page's Copy Link Address copies the link without trackers (#5274) | pending | - |
| 648e19824 | GPUI control socket: the engine tab tools and every devtools.* method | pending | - |
| 64c678994 | GPUI events pump: a coalesced page update keeps full screen and the requested address | pending | - |
| 654edb8f2 | GPUI Little Ardia: drop the address bar down from the header field (#5869) | pending | - |
| 669e8a220 | GPUI Peek: clean bottom corners with a thin frame; a pinch that ends off the card settles  | pending | - |
| 68b653fc3 | GPUI windows: closing a window that holds background pages no longer crashes (#5212) | pending | - |
| 6bb792549 | GPUI control socket: media.*: list, control | pending | - |
| 6cbc20541 | GPUI downloads: no file checks on every progress tick, and icons and Move to Trash run off | pending | - |
| 6de035c7d | Show Chrome Web Store as the install source in GPUI Settings (#6057) | pending | - |
| 6ea6073be | Picture in Picture: a setting makes Close pause the video (#6449) | pending | - |
| 6ef682bfd | GPUI sidebar: an emoji in a group name is drawn once (#5314) | pending | - |
| 6f950f5bc | GPUI: own the profile first, then snapshot it, then open it | pending | - |
| 70fc4f2b6 | GPUI WebKit: certificate challenges answer on the main thread, trusts are released on ever | pending | - |
| 70feaf00c | GPUI control socket: peek.*: list, open, close, toTab | pending | - |
| 7134615b5 | GPUI share picker: no WebKit tab is offered to share (#5638) | pending | - |
| 71ea180e7 | GPUI: page fullscreen and keyboard focus match the old app (#5207) | pending | - |
| 73fdb572c | GPUI quit and shutdown: delegate wraps, native attempt matching, drain fences, update hold | pending | - |
| 7650088bf | GPUI downloads: downloads show in their profile's windows, and a private window's download | pending | - |
| 76729edb3 | GPUI tab strip: the selected tab stays in view when a group opens or closes (#5648) | pending | - |
| 76f930ba6 | GPUI Linux/Windows: Ardia's own notifications reach the desktop (#5716) | pending | - |
| 775afd91b | GPUI Little Ardia: ⌘O and Open in Ardia open the page in the profile you switched to (#538 | pending | - |
| 77cff5e53 | ardia-app: last_window and local copy tests use real fixtures | pending | - |
| 797117aff | GPUI: a ⌘-clicked link opens in the space it was clicked in, not the last one (#5762) | pending | - |
| 7a32a8651 | GPUI control socket: bookmarks.*: tree, search, get, add, addFolder, update, move, remove | pending | - |
| 7b5824718 | Keep independently rotated cookies in their own engine (#5906) | pending | - |
| 7bcc74d2c | Tabs on top: the selected tab's body and feet meet on the same device pixel at every inter | pending | - |
| 7c3ffebbd | GPUI text fields: AppKit's standard editing keys in every TextInput (#5191) | pending | - |
| 7c75a0c6c | GPUI profiles: switching with ⌃1 / ⌃2 slides the sidebar pages again (#5798) | pending | - |
| 7d32a099b | Rust core: Netscape HTML bookmarks parser in ardia-import-core behind libardia_import (#40 | pending | - |
| 7ebbbc7b1 | Capture blocks: one readiness, viewport and generation instead of separate flags | pending | - |
| 7f63df4d2 | Mac PiP: restore two-finger trackpad resizing (#5926) | pending | - |
| 804013866 | GPUI windows: Settings and Little Ardia float under tiling window managers again (AXDialog | pending | - |
| 81b900891 | GPUI Downloads panel: a press outside closes it and still reaches the page (#5631) | pending | - |
| 824a430f4 | GPUI macOS: a shortcut on a command with no menu row runs from a focused page (#6535) | pending | - |
| 8307da08a | GPUI toasts: the fill and border sit on the hudWindow material, not under it (#5223) | pending | - |
| 865fe715c | macOS PiP: draw the video rim on its clipping layer (#6186) | pending | - |
| 887c3cc8e | GPUI profiles: holding Option in the Profiles menus opens a profile in a new window (#5224 | pending | - |
| 8aaf94e05 | GPUI theme: the Go button takes a custom theme's colour instead of the stock pink (#5669) | pending | - |
| 8c03e5670 | GPUI: keep shared Top Apps engine pages alive across shared-data Space switches (#5910) | pending | - |
| 8c31a51a3 | GPUI hidden instances nudge a window only when it wants a frame (#5635) | pending | - |
| 8c40169a6 | GPUI Linux/Windows: pages as native child views (web_slot, focus, hit-testing, reserved ke | pending | - |
| 8d092feff | GPUI WebKit tabs: a moved tab reopens in its new profile's store, and a tab put to sleep o | pending | - |
| 8ddda58a9 | GPUI port: Codex round 2 fixes to the engine lock, the backup and the channel switch | pending | - |
| 8f0a2f8f3 | GPUI Settings: pin material appearance, restyle inputs, and attach dialogs in Incognito Li | pending | - |
| 8f7b49afd | GPUI state: adopt parked pins with unpinned tabs and port session pin guard (#5913) | pending | - |
| 90a5bed01 | GPUI: a tab switch keeps the page you left up until the new page draws (#5671) | pending | - |
| 9316df5b6 | GPUI hidden instances honour allowAudio and allowOcclusion (#5626) | pending | - |
| 97ac24a5e | GPUI Peek: page commands with a Peek open act on the Peek (#5560) | pending | - |
| 982afeabf | GPUI Windows: single-instance hand-off and the control protocol over a per-user named pipe | pending | - |
| 984273434 | GPUI WebKit: right-clicking a WebKit page shows Ardia's menu instead of WebKit's stock one | pending | - |
| 99d90bf3c | Rust CI: core-rs tests off the fsync bottleneck, reuse the built xcframework, push-only ca | pending | - |
| 99f9bb893 | GPUI extensions: fix Chrome Web Store install main-thread deadlock (#5883) | pending | - |
| 9e78e4ee3 | GPUI Peek and Little Ardia: a scaled page view shrinks once, through its container layer ( | pending | - |
| 9e936344c | GPUI security: capture auto-accept switches, sign-in tab closes, notification scoping, tru | pending | - |
| 9eea68e9e | GPUI top strip: a group chip draws the group's own icon (#5241) | pending | - |
| a031a3075 | Fix the shrunken toolbar clipping on hover (#6082) | pending | - |
| a0c960281 | GPUI: the Top Apps calendar countdown pill uses the old sidebar badge fill (#5210) | pending | - |
| a0d76e972 | GPUI Linux/Windows: folder watch on inotify and ReadDirectoryChangesW, default browser (#5 | pending | - |
| a0e12b836 | macOS: fix native window/view lifetime and AppKit NSException crashes (#5925) | pending | - |
| a0ffe2669 | Engine: a .crx dropped on web content goes through the app's staging path (#5480) | pending | - |
| a1895c6e4 | GPUI: tab pictures are taken without resizing the live page (#5664) (#5672) | pending | - |
| a233b9b62 | GPUI images: decode web images through ImageIO thumbnails, bound animations by canvas (#57 | pending | - |
| a2efa8b86 | GPUI control socket: pins.*: folders, createFolder, renameFolder, removeFolder, addToFolde | pending | - |
| a503eb1ea | GPUI macOS: cancel active page trackpad scroll phase before interrupting input or focus lo | pending | - |
| a801ecb53 | GPUI control socket: splits.*: list, create, separate, removeTab, resize, flip, setOrienta | pending | - |
| abf0d7517 | GPUI page menu: Search with names and uses the default search engine (#5537) | pending | - |
| ac3ce6bb8 | GPUI app icon: web notifications show the picked icon (#5217) | pending | - |
| ad87342d0 | GPUI profiles: the profile switcher answers on the press (#5228) | pending | - |
| ae5de4845 | GPUI tests: fix folder_watch missing-folder FSEvents, isolate new_tab_links counts, and sh | pending | - |
| ae9fa61d9 | GPUI: automation approval toast held until a window exists; 1Password pairing toast after  | pending | - |
| aedda2931 | GPUI Peek: close Peek on unclaimed Escape from focused page (#5898) | pending | - |
| afa7ca3f5 | Capture blocks: supply present pointers in refresh regressions | pending | - |
| b0a7863f6 | GPUI downloads page: its list's scroll memory goes when its window closes | pending | - |
| b0ed6b1b9 | GPUI Downloads panel: keep panel open under modal row menus and verify page focus/one-clic | pending | - |
| b14c482c3 | GPUI control socket: airTraffic.*: rules, addRule, updateRule, removeRule, moveRule, setFa | pending | - |
| b1e724a47 | #5586 follow-ups: notification icon files, test-build auto-accept, switches after --, sign | pending | - |
| b203b0295 | GPUI downloads panel: a floating sidebar's Downloads button anchors the panel beside it (# | pending | - |
| b233d5995 | Show page loading as an accent glow and reset it when switching tabs (#6555) | pending | - |
| b53eacb8e | GPUI files: Move to Trash puts back a swapped-in file; time plugin start (#5717) | pending | - |
| b73ea877d | Keep the visible page when dragging from the floating sidebar (#6010) | pending | - |
| b7ad97200 | GPUI telemetry: clippy fixes in the integrated field groups | pending | - |
| b7fd95e81 | GPUI: links from other apps pass the old app's address allowlist, and Settings links open  | pending | - |
| b911ab1ce | GPUI: keep Chromium WebUI navigation in the tab (#6187) | pending | - |
| be30513cc | Linux updater: verify update manifests with ardia-update-core (#4014) | pending | - |
| c08216e11 | GPUI sidebar: hover held while the list scrolls; extensions in the sidebar field (#5288) | pending | - |
| c1314ced9 | Engine replica: newest cookie of a batch wins, sync writes share Chrome's quota, alarms ke | pending | - |
| c1343f377 | GPUI automation: approved config.json launchActions run once the first window is up (#5489 | pending | - |
| c147a9099 | Preserve deferred sync.json edits and migration recovery (#5409) | pending | - |
| c15ef08a7 | GPUI CRX drops: launch clean-up removes only folders it marked when staging | pending | - |
| c1a6e9ead | GPUI theme: a Dark-mode profile theme keeps the window dark; only the sidebar ink flips (# | pending | - |
| c225503c3 | Capture blocks: clear departed pointers and keep keys out of an active drag | pending | - |
| c2c87a549 | GPUI onboarding: Reduce Motion lands a section turn at once (#5373) | pending | - |
| c35ba34b6 | GPUI Live Folders: one feed for every window, and each window's clicks act in that window | pending | - |
| c4bed63c7 | GPUI profile switcher: the active profile keeps its icon when the others fall back to dots | pending | - |
| c61d6fdad | Keep local tab drops in their source window (#5986) | pending | - |
| c6337fa00 | GPUI: middle-clicking Reload duplicates the tab (#5740) | pending | - |
| c792872de | GPUI site data tests: each carry test works in a profile of its own (#5219) | pending | - |
| c894ed0bf | GPUI sidebar: keep pinned folders pinned when reordered above collapsed pinned folders (#6 | pending | - |
| c9293706b | Downloads panel arrow matches the panel, focused or not (#6484) | pending | - |
| ca083f301 | DevTools token connections stay out of private profiles and end with their approval (#5922 | pending | - |
| ca171489e | GPUI WebKit: media fault reports in Copy Diagnostics, sweep of history left by a failed cl | pending | - |
| cab835fdd | GPUI control socket: profiles.*: list, create, update, setLook, reorder, setDefault, delet | pending | - |
| cb76e7c33 | Engine API v2: fix the post-merge review findings (#5362) (#5463) | pending | - |
| cca131e0c | GPUI profiles: the window colour follows the pager across every page it passes (#5221) | pending | - |
| ced5b7857 | GPUI perf: cut idle wakeups by 83%, eliminate background polling & sync/extension/watcher  | pending | - |
| cf3a919df | GPUI control socket: downloads.*: list, pause, resume, cancel, keep, open, reveal, remove, | pending | - |
| cfb406714 | GPUI site panels: with the address field in the sidebar, a peeking sidebar's panels open b | pending | - |
| d240c35d4 | GPUI control socket: settings.* and search.*: get, schema, set, reset; engines, setDefault | pending | - |
| d491d5173 | Keep Calendar overlays usable and dark Classic favicons visible (#5957) | pending | - |
| d56852d9d | Rust core: Chromium bookmarks parser in ardia-import-core behind libardia_import (#3982) | pending | - |
| d88739f09 | Scale gate: step motion_clock by hand; fail when a slowed frame changes the motion (#5433) | pending | - |
| da0834656 | GPUI tabs: a reopened tab keeps its Back history at the next launch and the next reopen (# | pending | - |
| da44b8243 | GPUI navigation: restore the sidebar’s button animations (#5946) | pending | - |
| db8b313f3 | GPUI media card: a call shows the tab's mute instead of pause and 15 s skips (#5572) | pending | - |
| dd58a54a4 | GPUI macOS: install hidden menu aliases for secondary and custom shortcuts (#6193) | pending | - |
| dd703e08f | Tabs: Strike through strikes unloaded tabs without Fade (#4127) (#5724) | pending | - |
| df06b57db | Fix Liquid Glass swipe desync and cache sliding sidebar pages (#5915) | pending | - |
| df95fbb12 | GPUI screen share: sidebar rows and pinned tiles carry the share badge, and the share bar  | pending | - |
| e0389bbec | GPUI control socket: sync and live compile clean; the catalog fixture is read-only | pending | - |
| e1231d983 | GPUI file icons: one worker draws from a short queue, a failed icon is tried again, a late | pending | - |
| e1e433641 | GPUI control socket: menus.bar, menus.runBar, menus.open, menus.dismiss and menus.choose | pending | - |
| e2e54726b | Keep Sync row buttons tied to their devices and profiles (#6215) | pending | - |
| e31ec5692 | GPUI DevTools: follow engine dock layout instead of hardcoded right split (#5896) | pending | - |
| e367f8a5e | GPUI control socket: presets.*: describe, apply | pending | - |
| e4692f383 | GPUI Settings: route Site Settings and all deep-link callers to their exact destination (# | pending | - |
| e6966c1dd | Peek: with no page frame the bottom corners round like the card's (#5653) | pending | - |
| e7da21b3d | GPUI sync vault: read sealed files nonblocking, regular files only, within the core's limi | pending | - |
| e8ad1a5dd | GPUI profiles: the sidebar profile menu checks the colour of a themed profile (#5230) | pending | - |
| ea0c2ebec | GPUI control socket: the old app's method catalog as a fixture, and shared area helpers | pending | - |
| eb3ac8471 | GPUI extensions: refresh pinned toolbar list on registry events and Settings changes (#588 | pending | - |
| ebf3227bd | GPUI: Option+Delete in page fields and Option+letters in GPUI fields reach the right input | pending | - |
| ecce2fb1a | GPUI: register AdGuard's native messaging host (#5891) | pending | - |
| ef46b9c59 | GPUI: live folders share an in-flight source fetch; idle-profile unloader keeps profiles h | pending | - |
| ef733ef4b | GPUI Linux/Windows secrets: Secret Service and DPAPI stores, Chromium import keys (#5608) | pending | - |
| efa00bcc2 | GPUI: hourly update checks after an update, stale downloads replaced, and a glowing Update | pending | - |
| f16312a22 | GPUI: a number key back to a top app under the command bar only switches to it | pending | - |
| f31131802 | GPUI: Little Ardia link activation order and hand-off back to the sending app (#5386) | pending | - |
| f3f2dd57d | GPUI plugins & omnibox: query scoped hooks on empty query/Tab and render SF Symbols on too | pending | - |
| f5caba93f | GPUI Little Ardia: a press on the bar leaves keyboard focus on the page (#5240) | pending | - |
| f6f9769c8 | GPUI Settings: each window keeps its own search settle timers (#5500) | pending | - |
| f8cd93945 | GPUI media: the sidebar player's shadow isn't cut, and its close button sits in the card's | pending | - |
| f93fa9d4c | GPUI Little Ardia: autofocus search bar on blank open and close on Escape (#5877) | pending | - |
| f97890e9c | GPUI text fields: CJK and Thai word stops come from AppKit (NSTextView's own) (#5505) | pending | - |
| fb1137aa2 | Sync store: an archive records which legacy inputs were folded, so a stop's unfolded archi | pending | - |
| fbcea68f2 | Rust core: ardia-update-core verifies signed Linux update manifests, with a C ABI and shar | pending | - |

## Batch 1 attempt (no rows decided)

| Commit | Probe | Result |
|---|---|---|
| 0220ca35b | parent dd58a54a4 (worktree w-rust_rows_fresh, detached), `timeout 1800 cargo test -p ardia-state --lib bookmark`, log probes/0220ca35b_parent.log | infrastructure error: rc=101, "could not write output to target-rust_rows_fresh/.../*.rcgu.o: No such file or directory". Build never reached tests. Not a fail or pass. |

Probe-surface note: 0220ca35b's own tests are inline `#[cfg(test)]` modules in crates/ardia-app/src/bookmark_engine.rs (about 12 tests, e.g. bookmark_key_updates_round_trip_in_place_and_rebuild_stale_cache). The ardia-state probe above is not the commit's own surface, so it cannot decide the row. The correct probe needs `cargo test -p ardia-app --lib bookmark_engine` on the parent.

Load: 260-275 (1-min) at 18:50-18:53, above the 100 gate. No cargo run started after the failure.

## Batch 1 (0220ca35b first) — infrastructure log, no rows decided

| Attempt | Command | Result | Class |
|---|---|---|---|
| 1 | parent dd58a54a4, `cargo test -p ardia-app --lib bookmark_engine`, no PATH pin | "No executable cargo found for current version" (asdf, no version set) | infra |
| 2 | same, PATH pinned to rustup 1.100.0 bin | timeout 1800, rc=124, still compiling zed-reqwest / http_client_tls / ardia-state | infra (timeout, not test) |
| 3 | same, warm target dir | rc=101 "failed to determine package fingerprint for build script for ardia-app v0.3.0 ... Operation not permitted (os error 1)" | infra (cargo write/IO error) |
| 4 | same, after load fell to 24 | identical EPERM, rc=101 | infra |

Diagnosis so far: ardia-state compiles on this tree; ardia-app build-script inputs (crates/ardia-app/build.rs, swift/translate) are readable and owned by darwin; target-rust_rows_fresh has no root-owned or immutable files; no other process uses this CARGO_TARGET_DIR (other workers' cargo/rustc run with their own ardia-target-* dirs). Cause not identified.

Status: 0 of 10 batch-1 rows decided. No commits, no pushes. Next action: investigate the ardia-app build-script EPERM (possibly macOS file-access denial on a path the build script's child processes touch) or switch the probe to a fresh CARGO_TARGET_DIR.

## Blocker (batch 1 stopped, 0 rows decided)

1. Host file access: /Users/darwin/.config is a symlink to /Users/darwin/Documents/Areas/Tech/Neved4/Utilities/config/dotfiles/config. Reads through it fail with "Operation not permitted (os error 1)": git reads ~/.config/git/config and ~/.config/git/ignore, and cargo's ardia-app build-script fingerprint hits the same EPERM (attempts 3 and 4 above). Plausibly a macOS protected-folder (Documents) denial for this process. Workaround used for git only: GIT_CONFIG_GLOBAL=/dev/null GIT_CONFIG_NOSYSTEM=1. This does not fix cargo.
2. Worktree integrity: w-rust_rows_fresh (detached at parent dd58a54a4) shows 61 tracked files deleted from disk (engine/patches/build/*, tests/fixtures/plugins/v2-showcase/dist/index.js, several .png/.icon files) and 2 modified (scripts/engine/series-bases.tsv, scripts/engine/ci/seal-artifact.sh). Not created by any probe command I ran. Left untouched: no git reset, no checkout, no worktree removal. Git refused checkout of head until this is resolved.
3. Probe-surface note (unchanged): 0220ca35b's own tests are inline in crates/ardia-app/src/bookmark_engine.rs.

Needed from owner: confirm the EPERM cause or grant access to ~/.config, and confirm that w-rust_rows_fresh may be reset (git reset --hard + git clean on that worktree only) before batch 1 resumes.
