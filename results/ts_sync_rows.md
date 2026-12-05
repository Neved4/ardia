# packages/sync and packages/shell TS rows: results (worker /root/ts_sync_rows)

Status: DECIDED. Every TS-touching undecided row under packages/sync and packages/shell has a status below. Five sync fixes are covered and pushed to test/property-tests. Twenty-five sync rows are skipped with a diff reason. One hundred three shell rows are skipped as a batch, because packages/shell no longer exists at head.

Branch: test/property-tests on Neved4/ardia (fork). Work worktree: w-ts_sync_rows (branch work/ts_sync_rows). Pre-fix worktree: p-ts_sync_rows (detached, moved to each row's <commit>^ before its check).
Toolchain: Node 24.23.0 (asdf). Test style: seeded loops in node:test. No fast-check. Each seeded file loads emptyScope from scopeState.ts when present and from scope.ts on older layouts. Probe rule: a test counts only if it fails on <commit>^ and passes on head.

## Covered (test pushed, fails on parent, passes on head)

| Ref | Area | Invariant | Status | Pre-fix result |
|---|---|---|---|---|
| a24962308 | sync join | a joining scope does not finish joining while a file from another device is held back (pending or damaged inside the give-up window), and takes the remote setting | covered: 8f227220e (scope.joining.property.test.ts) | fails on a24962308^ (c861cf14d): 50/50 'joined while a file was still held back' (earlier pending-only fixture passed on parent, so it was not counted) |
| 1aa62f361 | sync shared data | a publish-after-pull adapter does not publish while a file from another device is damaged; once whole, the share goes out | covered: 6da793e2a (scope.sharedDamaged.property.test.ts) | fails on 1aa62f361^ (69e15d753): 25/25 'published share data while a file was damaged' |
| b6cff9ce5 | sync shared data | a joiner with an older local share copy does not publish it over the scope's record; it takes the scope's value after its first pull | covered: ad39f6a82 (scope.sharedStale.property.test.ts) | fails on b6cff9ce5^ (8d71040cf): 25/25 'the scope's share value was overwritten by a stale copy' |
| b5b2be243 | sync extensions | an extension installed on one device arrives on another turned off and not incognito; its pin comes across | covered: 0272486bc (extensions.arrivesOff.property.test.ts) | fails on b5b2be243^ (7624af095): 25/25 'arrived enabled' (fixture forces enabled-on-first-device so every seed exercises the bug) |
| 6b08ba9b4 | sync companion | pinning an address that already has a bookmark adds no second bookmark, from any profile | covered: e861f84e5 (appended to companion/companion.test.ts, reuses joined()) | fails on 6b08ba9b4^ (97faf1094), using the parent's companion.test.ts with the block appended: 25/25 'pin 2 of ... added another bookmark' |

## Skipped (diff-based reason)

| Ref | Diff evidence |
|---|---|
| 267c89036 | packages/sync/src/scope.ts only removes the ApplyRecords.stamp member; no packages/sync code calls it. The folder-name rule is in apps/browser/src/sync/adapters.ts and tileFolders.ts (outside this area). |
| 428ff32ff | Adds the same ApplyRecords.stamp member in packages/sync/src/scope.ts, reverted by 267c89036; net zero at head. Logic in apps/browser/src/sync/adapters.ts. |
| 37b0b0bcb | scope.ts and scopeState.ts remove the awaiting and given callbacks from Adapter.extract. At 37b0b0bcb^, 'awaiting' appears only in scope.ts and scopeState.ts; no adapter in packages/sync implements it, so the effect is in apps. |
| 4daf335ca | scope.ts (11 insertions, 29 deletions) rolls back the dropped and held plumbing to per-adapter publish-then-apply, with scope.test.ts (132 lines) and docs/sync.md. It is a rollback of several behaviours, not one invariant. |
| 2a10a1a17 | sharedFolders.ts, one line: adds error?: string to the exists:false member of SharedListing. Type-only, no runtime change. |
| b7687c252 | scope.ts, one line: parseSyncFile becomes exported. The Linux folder choice and move behaviour are outside packages/sync TypeScript. |
| 34786e517 | Not probed. scope.ts and scopeState.ts replace full-map scans with putRecord, dropRecord, recordsWith and touched-key tracking. The record set produced is the same, so a correctness test would pass on the parent (the probe rule applies), and the change is cost only. |
| fa92aaf4e | Not probed. The commit's own tests import baseKeyIndex.ts, which is absent at fa92aaf4e^ (missing symbol). scope.ts and scopeKeys.ts change which records are walked; output is unchanged, so only cost differs. |
| 785d069e3 | sharedFolders.ts (14 lines) adds identity types, SHARED_FOLDER_REFUSED and identity parameters. Enforcement is in ios/Core/SharedFolderDirectory.swift and tests/SharedFolderRaceTests.swift (Swift). |
| 9feba75e6 | Feature: Android sync through Google Drive. Adds outgoing.ts (74 new lines) and companion/cycle.ts changes. New behaviour, not a fix. |
| ec14d33a6 | Feature: iPhone fills synced passwords. Adds companion/logins.ts (85 new lines). New behaviour, not a fix. |
| 96b8c6e3e | Feature: Ardia for iPhone. New companion modules (cycle.ts +306, view.ts +369). Not a fix. |
| 43c1cd277 | Initial sync core: scope.ts +426, order.ts, hlc.ts and native.ts new. Not a fix. |
| 1e9adc44f | Host API schema: generated/native.ts (+55) and Swift modules. No TypeScript logic change. |
| 7064a2257 | Cleanup: removes dead exports and helpers across sync TypeScript. Behaviour-preserving per its title and hunks (renames of unused names). |
| 17c57c4a1 | Vault crypto and recovery phrase move to the Rust core. TS side is an 18-line scope.ts change; behaviour is in Rust and Swift tests. |
| 0d24eca70 | companion/index.ts adds one export so the phone sync script can call buildView. Test wiring only. |
| 73d034acf | Refactor: touched-key tracking moved out of scope.ts (105 lines) into scopeKeys.ts (+96). No behaviour change in its hunks. |
| 012644e4a | native.ts (+1 line) plus Windows Swift interop tests. No TypeScript logic. |
| 77fd50c0b | extensions.ts, one line: removes dead code. Dead-code removal. |
| 2c27b637e | Comment removal across TS (scope.ts, scope.test.ts) and scripts. No logic. |
| 6a625209e | Rename Arcadia to Ardia across package.json, native.ts, scripts and Swift. Name change only. |
| 7f80918a8 | Rename Netnyahoo to Arcadia across package.json, native.ts, scripts and Swift. Name change only. |
| 6adab2140 | scope.ts: removes 10 lines of exports nothing uses. Dead-code removal. |
| f2c0e2512 | Comment cut across TS (canon.ts, hlc.ts, order.ts, scope.ts). No logic. |

## Shell rows: skipped as a batch

Reason: packages/shell was deleted in c28afdf1f (Retire legacy desktop build and release paths, #6112). The last commit that touched it is c28afdf1f itself. At origin/main, `git ls-tree origin/main -- packages/shell` returns 0 files. For all 103 undecided TS-touching shell commits, the touched packages/shell .ts/.tsx paths were checked with `git cat-file -e origin/main:<path>`: 0 of 103 have any live path. No head code exists to pass a test against, so the probe cannot be satisfied. Overlap with the sync list: 7 commits touch both packages/sync and packages/shell (1e9adc4, 7064a22, 2c27b63, 6a62520, 7f80918, 6adab21, f2c0e25). They are decided in the sync table above and left out of this list.

| Ref | Subject |
|---|---|
| c28afdf | Retire legacy desktop build and release paths (#6112) |
| 3c8b396 | Engine crashes: a failed check names its source line and where its task was posted (#4517) |
| f3919fc | Sidebar, tiling menu, Playing now card and pinned tabs: four fixes from the 4b batch (#452 |
| f47cee3 | Hidden sidebar: the edge peeks while the screen is shared in Slack (#4103) |
| 033771b | Mac crashes: name how the process ended, fix the RendererStartupHelper CHECK, gate release |
| 1ea4937 | macOS: dev-only WebUI shell flag (ARDIA_SHELL=webui) and apps/desktop --mode mac target (# |
| 929ff84 | Peek: the card's top-bar buttons take a press while the card is pinched (#4190) |
| 100c63f | Plugins: official copies move into place before they're sealed; symlinked ~/.local/bin wor |
| 479e79f | Onboarding: one scrolling column of questions beside a live preview, opened by a full-scre |
| bdf59bd | Control socket: spaces, tab groups, bookmark folders and silent file upload/download arms  |
| 322eb69 | Verify Windows update manifests with Ed25519 via ardia-update-core (#4065) |
| ebf5eaa | Session: a damaged session.json is kept aside and restored from a daily backup, never writ |
| b3ab782 | Privacy: audited list of every host Ardia contacts, test-enforced, and notification icons  |
| cd51257 | Mac app: stamp which engine it was built against and fail fast on a mismatched public inte |
| 1bd0e87 | Hover: the highlight follows a moving pointer while a list scrolls, and never lands on a p |
| 764dedd | Window drag: macOS moves the window again on 27.2+, so tiling, snapping and Spaces work (# |
| 78dce03 | Command bar: the inline completion no longer blinks off and on with every keystroke (#3699 |
| 61a3e48 | Mac: a press that brings Ardia forward reaches AppKit, so hover and the caret don't die (h |
| 9838bf8 | Official plugins: fetched on Install, trusted by the pin; 0.2.47 installs keep working (#3 |
| 45964a6 | Toolbar: the address field's loading glow is one native view (#3169) |
| ea0e561 | Hidden sidebar: the pointer crosses a shared screen edge freely, and coming straight back  |
| a5270eb | Control socket: answer prompts and native menus the way a person does (#2827) |
| 6e77413 | Control socket: sync writes, extension install and settings, engine and URL settings, libr |
| b9f9641 | Control socket: full control of the profile, self-describing methods (#2811) |
| df0413e | Peek: Genie open and close on a native stage, seamless Open as Tab (#2168) |
| a1e1762 | The ardia command leaves this repo: Ardia pins, bundles and offers it as the official Comm |
| 513b0ad | Plugin host fixes from the diff review |
| a0f06cd | Picture in Picture: Cmd+Tab returns to the browser window instead of the floating video |
| 1785d13 | Little Ardia: a link from another app no longer flashes the main window first |
| a6e4974 | Freeze monitoring: sample the stuck thread to say what caused a freeze, and keep a local r |
| 7b69546 | Freeze monitoring: count main-thread and JS-thread stalls, GC time and page hangs |
| 32494fe | Telemetry: one consent generation, and nothing from while sharing was off is sent later |
| 5769572 | Windows menus: commit the switcher after a missed modifier release |
| d842315 | feat(omnibox): copy a suggested page's full URL from the command bar |
| 24b013c | WebKit tabs: count the 英数 and かな keys handed to the input source |
| dbc6f4b | Paste telemetry: count edit keys a page hands back, accepted or refused, and the first one |
| 651f4b5 | ⌘T: letters typed right after it reach the New Tab box even when the app is busy |
| b8f2599 | Crash reports send the kind of JS fatal, not its text, and give Hermes's message to the ab |
| de5bf6f | Crash reports name the JS error that stopped Ardia, from Hermes or React Native |
| ac48185 | Tabs on top: the edge fade is one mask over the strip, not a fade per tab |
| f6e8460 | Launch timing: record Chromium's startup, the AppKit launch marks and whether a login item |
| 4fa9a15 | Windows pop-ups: a pop-up keeps Ardia running, and the last window's close is the one that |
| 1ae0c5d | Minimalism mode, Hide anything and Reading mode, after the Search browser (#1792) |
| bf291de | Window resize: Option and Option+Shift resize from the centre smoothly instead of jumping  |
| 60ba06f | Live folders: the Repositories submenu stays open while you pick repos (#1744) |
| 7c88a08 | Idle: title-bar drag regions rebuild when the pointer can reach them, and AppleScript stat |
| c84a22c | Themes: a theme file sets fonts, sizes, spacing, layout and icons, not only colours |
| bcf2314 | Windows app links: deleted profiles stay closed, launches count when they happen |
| 2ce05fe | Windows package: native module types come from the shared contracts |
| 4c5d9a3 | Report a Problem: a recording draws only its own window, its PiP and its child windows, an |
| 0806a7a | Launch telemetry: perf_launch splits the time before JS into the engine, the early window  |
| dacc679 | Report a Problem: the recording shows Picture in Picture, hidden like a page unless pages  |
| bcb5c13 | Updates: switching the channel checks the new channel at once and says what it found |
| 39bd206 | Location: allowing a site asks macOS for Ardia's location access |
| cb51558 | Dock: a click brings the main window forward while a video plays in Picture in Picture |
| 0a848e6 | Windows: the app draws its own window buttons, so no band sits above the page |
| 5e1e1d4 | Translate: a translation's model work opens with it and is cancelled whenever it ends |
| cac4e0a | Translate: a styled answer that doesn't map back never blanks a node, released translation |
| b756cf3 | Calendar: Connect opens the Calendars privacy pane when macOS won't ask, and says why |
| d528c35 | Web notifications: record why macOS refuses one and count the ones the page script sees |
| bc64726 | Profile switch: record the native swap time (swap_ms, profile_loaded, held_timed_out) |
| c27105b | Report a Problem: one sheet for bugs, slowness and ideas, with a page-safe window recordin |
| efa56a4 | Telemetry: session ids, a 7-day local copy, the 14-day watch and anonymous names in Privac |
| b0a44db | Telemetry: no native exception reasons, crash context only from before the crash, opt-out  |
| 462732b | Telemetry: helper crashes, crashes after an update, crash context and hardware for opted-i |
| e8f4143 | New Tab page: dropped files, links and text open in that tab |
| 11d1411 | Customize Ardia from files and drive it from the ardia command |
| d20e611 | Shell events: a sink retires with its module's lifetime, so a URL or notification response |
| 7161796 | Shell: ArdiaShell splits into ArdiaAppWindows, ArdiaFocus, ArdiaMenus, ArdiaDialogs and Ar |
| fffb83a | Shortcuts: JS resolves every menu binding once and the menu bar only applies them |
| fb3842f | Shell: ArdiaApp splits into ArdiaUpdater, ArdiaNotifications, ArdiaScripting and a Debug-o |
| 1de6e43 | Menus: the menu bar's titles and default keys come from the command catalog, generated int |
| 1bfa89b | Shell: typed calls into ArdiaCore, no compatibility probes |
| 0723b72 | Appearance: page scroll bars can be thin overlay bars, even with a mouse |
| 2902b9e | Translate: long paragraphs, side-by-side buttons and lines the fast model hands back all g |
| 76669d6 | Sidebar: tab titles run to the row's edge unless the row is hovered |
| 3b1de13 | Windows: main windows open and close with Little Ardia's motion |
| 99c71fc | Downloads: the panel hangs from its button, and its blur shows through |
| 9e44a9b | Floating sidebar: it stays out while its menus, hover card, rename or icon picker are in u |
| 5957ee0 | Peek: preview a link over the page, as in Arc |
| b835724 | Nested groups: a group can hold groups, and Arc's folders come back as them |
| 8967654 | Test instances: a private clipboard, real clicks and timed key presses |
| dac12d6 | Tab list: files and links dropped from other apps open as tabs where they land |
| 7383076 | New tab can open the command bar (Arc's), and a Move to Pinned shortcut that toggles |
| 56296f1 | Tab group colour menu: each colour shows its swatch again |
| c55e72f | Kill switches read their environment in Release builds too |
| b5bcae9 | ardia command: control server, install and upgrade from the app |
| 3679f30 | Peek: the left-edge watcher's system-wide pointer monitor runs only while it can fire |
| 7b54555 | Peek: the hidden sidebar stays out with the pointer 24 pt off it, and an overshoot to the  |
| 1f08438 | Keyboard shortcuts: every listed shortcut can be rebound, and it takes |
| c9914fe | Hover check: leaves before enters, scrolls through the check, enters wait for mouse-up |
| 21fb480 | Sidebar: hover follows the layout, and tabs animate inside groups |
| 8995438 | Page full screen never pops the video out: one rule for when the user left a page, one pla |
| 1890779 | Shortcuts: ⌘1–⌘9 wherever the focus is, and Chrome's keys beside Dia's |
| d879790 | Profile switching: no empty or blank frames, and continuous swipes keep working |
| 65c7ebf | Opt-in telemetry: crash reports, errors and coarse usage, off by default |
