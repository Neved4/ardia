# scripts/, tools/, tests/ rows (worker /root/ts_sync_rows; engine_scripts_tools)

Status: IN PROGRESS. Covered and pushed: 3 (7087093, 16dbd8f, 82eee27 = 9405b5510). Skipped with diff evidence: 25 (all touched files absent at origin/main 72972ad73). Not yet decided: 84 rows (87 minus 7087093, 16dbd8f, 82eee27) with live files (listed below). patches/ and engine/ not started.

Branch: test/property-tests on Neved4/ardia (fork). Worktree: w-engine_scripts_tools (branch work/engine_scripts_tools). Pre-fix worktree: p-engine_scripts_tools.

## Covered (fails on parent, passes on head)

| Ref | Area | Invariant | Test file | Pre-fix result |
|---|---|---|---|---|
| 7087093 | scripts/agent guard-kill | a kill whose target comes from a pid search is refused, however the search and kill are wrapped | scripts/agent/guard-kill.property.test.mjs (7dad894c6) | 7087093^: 21/40 search-kill commands allowed; head 40/40 refused |
| 82eee27 | scripts/ci prune-caches | under --main-only, every non-main cache of the prefix is removed and no other branch cache is | scripts/ci/prune-caches.test.mjs (9405b5510) | 82eee27^ (dc54c1017): 25/25 "wrong caches removed"; head 25/25 pass |
| 16dbd8f | scripts/agent ci-status | a head first seen now is not green inside AC_CI_SETTLE seconds | scripts/agent/ci-status.test.mjs (b5341a870) | 16dbd8f^: 10/10 answered green at once; head 10/10 timed out (124) |

## Skipped: changed files absent at origin/main

Each row: every scripts/, tools/ or tests/ file the commit changes is absent at origin/main 72972ad73, so no head code exists to pass a test against.

| Ref | Subject | Changed files (all absent at head) |
|---|---|---|
| 75a3fd6 | build-cache slot-evict: report every slot it can't drop and exit nonzero | scripts/agent/build-cache scripts/lib/build-cache.test.mjs |
| b5436b0 | Mac WebUI Wave E: Downloads, Finder/system APIs, extension views, PiP and deep links (#434 | scripts/mac/webui-engine/apply.sh scripts/mac/webui-engine/src/ardia/mac/BUILD.gn scripts/mac/webui-engine/src/ardia/mac/ac_mac_extension_view.h scripts/mac/webui-engine/src/ardia/mac/ac_mac_extension |
| a30e350 | Mac WebUI Wave C: full TabCommand and PageBinding events (#4338) (#4349) | scripts/mac/webui-engine/dev-copies.tsv scripts/mac/webui-engine/src/ardia/mac/BUILD.gn scripts/mac/webui-engine/src/ardia/mac/ac_mac_page_commands.h scripts/mac/webui-engine/src/ardia/mac/ac_mac_page |
| 635ddbb | CI: the PR bots spend a fraction of the shared GITHUB_TOKEN budget (#3882) | scripts/ci/route-runner.mjs scripts/ci/route-runner.test.mjs |
| f6abe02 | Windows CI: real input beside the launch checks, pnpm install retries, and a working first | scripts/windows/launch-smoke.ps1 scripts/windows/tour.ps1 |
| a31578a | CI: move long Checks, Linux and Android jobs to Boat when GitHub runners are busy (#3749) | scripts/ci/route-runner.mjs scripts/ci/route-runner.test.mjs |
| 6cc7ce1 | CI: split the slow paths across runners and keep build caches (#3029) | scripts/linux/ci-checks.sh |
| 5c5be08 | Windows tour: a failed required stop is recorded, not fatal, and -Required keeps its value | scripts/windows/tour.ps1 |
| a6e1069 | Windows link checks: real-input Peek retries only clicks that never reached the page, and  | scripts/windows/launch-smoke.ps1 |
| dcf48e1 | Windows link script checks: a taken Peek click is judged by its missing click event | scripts/windows/launch-smoke.ps1 |
| bbbbcb4 | Snap keys: try two strategies side by side behind ARDIA_TEST snapKeys | scripts/windows/launch-smoke.ps1 |
| 2b4392e | Windows self-check: a requested about:blank stays about:blank through a download | scripts/windows/launch-smoke.ps1 |
| ad0d7b5 | Windows: mount windows after the instance loads, and restore dropped letters only on proof | scripts/windows/tour.ps1 |
| 4dd6ac4 | Windows: put back the letter the text field's stale first change erases, and mark New Tab  | scripts/windows/tour.ps1 |
| c895233 | Windows key hold: modifiers kept by side, no replay without a ready field, readiness only  | scripts/windows/tour.ps1 |
| e036e58 | Windows smoke: a page's hover ends when the pointer leaves the window through the top band | scripts/windows/launch-smoke.ps1 |
| c6319f8 | Windows CI: the test gate is checked against three walk-arounds, and stops only what it st | scripts/windows/launch-smoke.ps1 |
| 36c1df5 | Windows CI: a test instance's remote debugging is proven by the port answering, not by Dev | scripts/windows/launch-smoke.ps1 |
| 080432b | Windows CI: the engine's test gate is checked with remote debugging and reauth=granted | scripts/windows/launch-smoke.ps1 |
| 53aa45e | Windows import: Arc and Zen spaces, Firefox and Zen passwords and cookies | scripts/windows/launch-smoke.ps1 |
| f2369c4 | Windows: Ardia registers as a browser and knows when it is the default | scripts/windows/installer-check.ps1 scripts/windows/installer/Ardia.iss |
| a4f2ca2 | Windows: delete a profile by its folder only when its id maps to it exactly | scripts/windows/launch-smoke.ps1 |
| fd7df52 | Windows self-check: a decoy folder and a held earlier removal, against the current profile | scripts/windows/launch-smoke.ps1 |
| ce3c32f | Windows: the app opens its own windows | scripts/windows/launch-smoke.ps1 |
| 31ca246 | Telemetry: remove PostHog | scripts/stats-snapshot.mjs |

## Also skipped: 635ddbb (route-runner)

| 635ddbb | CI: the PR bots spend a fraction of the shared GITHUB_TOKEN budget | scripts/ci/route-runner.mjs is deleted at head by 3ee5a9ccc (CI: run on Blacksmith and drop the Boat overflow, #4129). The fix's invariant has no head code. A seeded test was drafted and not committed. |

## Not yet decided: rows with live files

These still need a hunk read, a probe where the invariant is testable, or a diff-based skip. Most are GPUI, CI workflow, Windows PowerShell, release or Chromium-engine plumbing that a node test cannot reach.

| Ref | Live files | Subject |
|---|---|---|
| 0c9a2d4 | 2 | Land checks the closing issue itself, and a guard keeps privileged workflows on default-branch code  |
| 166278c | 3 | GPUI release smoke: run on unlocked macOS 26 runner and harden AX probe (#6191) |
| c74f29e | 2 | Android Talk to Me: the speech engine, Phonon through a JNI shim (#5975) |
| 116e8ad | 3 | Fix recurring GPUI CI test flakes and --touched CI fallback empty --crates guard (#6095) |
| 6104df5 | 1 | GPUI systemic audit: adjacent Escape/routing/control/timer fixes and deterministic invariant suites  |
| 0d02d29 | 1 | GPUI menu bar: checkmarks, greyed items, live titles, Bookmarks/Extensions/History lists (#5232) |
| 565345a | 1 | Fix GPUI history swipes, sidebar media, and Tab Switcher settings (#6030) |
| 8ce57b2 | 3 | Parallelize Windows and Linux desktop CI (#6016) |
| b2d4d0d | 5 | Gate GPUI parity and real-app UX invariants in CI (#5997) |
| c800630 | 10 | GPUI CI: run portable checks in parallel with macOS verification (#5880) |
| 23f8fc9 | 2 | GPUI: the app icon follows macOS's Dark, Clear and Tinted icon styles (#5760) |
| 7087093 | 2 | Kill guard: refuse a kill in the same command as a pid search (#5376) |
| 0f0e732 | 5 | Engine CI: main publishes the Windows arm64 engine and pins prebuilt.json (#5616) |
| 348abb9 | 4 | GPUI dev builds are named Ardia Dev and wear the old Debug icon; release keeps Ardia (#5665) |
| ad052dc | 2 | GPUI on Linux and Windows runs attached to the host's loop and hosts native child windows (#5118) |
| 16dbd8f | 2 | ci-status: a wait never answers for another head (#5657) |
| 0926937 | 3 | ci-status: no hanging on a stuck poller, no falling back into a spent API limit (#5574) |
| 5958731 | 2 | locked: the next caller breaks a hold whose command is gone (#5564) |
| dfde63c | 5 | Engine CI: seed the Windows arm64 engine on a macOS runner (#5546) |
| 57d7e2c | 1 | GPUI: match a page's new tab to the clicked link; blocked links open behind; Hide Element from the p |
| dbf6220 | 6 | ci-status: one shared CI status cache per Mac, so agents stop polling GitHub (#5471) |
| ddb3a26 | 2 | Engine CI (Mac): fast parallel tree fetch, index by fixed name, and Mac builds from a branch dispatc |
| 5201a84 | 2 | GPUI CI: race lab in its own test lane, one cache per Cargo.lock saved by main's pushes (#5168) |
| fe14acb | 1 | Lint: flex-text-without-min-width is an error (#5445) |
| bbe7799 | 3 | CI: one Metal toolchain install with retries for every workflow (#5324) (#5330) |
| 7aa5c7d | 5 | Push guard: run the newest guard everywhere, gate plain git push, fix the record flake |
| 13108d9 | 3 | Release smoke: the signed carry-over runs its copies in the runner's own home |
| 06ba91b | 2 | Release smoke: the signed carry-over's fake home has the test keychain as its own |
| 497e6a7 | 5 | Release review round 5: feeds read as XML, keychain reads checked, the race covers ownership |
| 5cadbb7 | 2 | GPUI port: Codex round 3 fixes to the start's ownership, the backup and the switch, and the conventi |
| abe86cf | 5 | GPUI nightly: Codex round 3 fixes to the gate, the sign binding, the floor and the readers |
| f49d55a | 2 | GPUI nightly: Codex round 2 fixes to the gate, engine table, floor and carry-over |
| 2cc86e0 | 4 | GPUI nightly: Codex round 1 fixes to the gate, engine floor and smoke |
| bcb97f4 | 5 | Engine CI: authenticate the Mac index before using it, and tighten the access sync and the store |
| 6fbdf6d | 10 | Engine CI: close the review's gaps in the gate, the store, the access sync and the seed |
| f484633 | 3 | Engine: pin Chromium 158.0.8127.88 on Helium 0.22.4 |
| a964650 | 1 | macOS WebUI dev engine: Liquid Glass (NSGlassEffectView), native menus, and non-activating NSPanel p |
| b384e45 | 1 | Windows: pin engine windows-engine-20261124-2 (#4118 WebUI shell) and bring the WebUI pilot checks u |
| be30513 | 5 | Linux updater: verify update manifests with ardia-update-core (#4014) |
| f618c89 | 19 | Windows: pilot the shared desktop UI on Chromium WebUI behind --ardia-shell=webui (#3754) |
| 307b1a5 | 3 | Engine key: read platform sets in series selectors and GN conditions, keeping every published Mac an |
| bb040d8 | 3 | Release: a one-second preflight that fails before the build (#3798) |
| bae0bc9 | 7 | CI: lock the regression tests of closed bugs, and check the tests the parity doc cites (#3810) |
| ff9c626 | 2 | Engine: watch Chromium and Helium upstream and lint that the pins agree (#3804) |
| 7e10e21 | 6 | Engine key: hash the Windows engine's own build plan, keeping the Mac and Linux keys and their histo |
| 0edeca0 | 1 | CI: split browser tests from 3 to 6 shards, synced with Boat overflow (#3766) |
| c0857bf | 3 | Engine: Helium 0.22.2 (canvas noise fixes) on Chromium 158.0.8127.36 (#3595) |
| de881e3 | 1 | CI: run only the checks affected by each change (#3618) |
| 6105e53 | 2 | Agent rules allow worktrees; quiet outside PRs go stale and close (#3599) |
| 82eee27 | 2 | CI: un-starve ubuntu-latest, stop cache thrash, compile the Mac app on PRs (#3589) |
| 7707f3d | 4 | Agent tooling: a pointer lock, and test instances download into their own folder (#3110) |
| 9e790dc | 5 | Merge pull request #2086 from HarshitRuwali/linux-followups |
| 35ce1a4 | 2 | Engine symbols: concurrent symbolication runs, every release searched, an exact backfill |
| 347c700 | 4 | Engine crashes get names: each published engine carries its dSYMs |
| efc8f5d | 4 | Linux: each published engine keeps its symbols by build ID, and symbolize.py names crash frames |
| d2d318a | 1 | perf benches: a copy given a bundle runs that bundle, even with Metro up |
| b63fc7d | 9 | Windows: block autoplay per site and everywhere, as the Mac does |
| 789df21 | 8 | Linux: .deb and AppImage packages, and a launcher that decides the sandbox |
| 93cbb61 | 1 | Release: every nightly and stable ships Windows installers and their engine's source, and refreshes  |
| 9b8bbe6 | 3 | Windows Memory Saver: fix what engine -14 showed |
| 13430b8 | 14 | Windows Memory Saver: the engine keeps pages in use for every discard, not only the budget's |
| 9f61138 | 4 | Windows engine inputs: a check that runs on every PR, without a Chromium tree |
| 14a4f71 | 1 | Release channels: one version and Stable/Nightly on Mac, iPhone and Android; Dev builds get their ow |
| 352deef | 3 | Linux: an installed Ardia starts on Ubuntu 24.04, with the sandbox on |
| b34073e | 3 | Windows engine: the gate refuses aliases of the approved folder and more switches, and a test instan |
| 337fc43 | 8 | Windows engine: one test-instance decision, made before the app loads and handed to it |
| 5905785 | 1 | Test launcher: the lsof port check also gets a 20 s timeout and three tries |
| ba9fa75 | 1 | Linux: follow upstream's new main, and the review fixes |
| cea951c | 4 | Linux: the ardia command, versioned release packages, userscripts, config and themes |
| 5e2f7c8 | 4 | Windows: pages sit where the UI puts them at any display scale, and test launches get the Mac's swit |
| 1a44793 | 5 | Windows engine: the ac_* calls build on Windows and answer through engineCall |
| eb62d94 | 12 | Chromium for Windows: a runnable package, and ARM64 |
| 94a1f46 | 1 | ardia command: HTML5 drag interception is allowed on the token path |
| eb2f903 | 1 | ardia command: a drag goes to a CDP session only if its own press and move started it |
| 6a9e01e | 2 | WebKit pages block ads and trackers with uBlock Origin Lite's rules |
| 53565de | 8 | Release scripts: one appcast parser, one version-to-channel rule, one copy of each test harness piec |
| 5ee862f | 1 | Release notes: each release's before-and-after film plays on its page |
| 7270420 | 3 | Scripts: extra launch variables merge with the defaults by key |
| 7233baf | 1 | Scripts: a Debug build's code is in Ardia.debug.dylib, so look there for ArdiaLaunchConfig |
| 3ee247e | 1 | Telemetry: every copy sends one anonymous "opened today" count a day, sharing on or off |
| 01d0bf2 | 1 | Content blocker: Helium's uBlock Origin when the engine has it, with each profile's settings moved o |
| 606b9f1 | 1 | Releases: a nightly channel beside stable |
| 52194ad | 3 | DMG: review fixes for the window's scripts |
| 0063699 | 1 | Extension popups: openPopup checked on Release builds, and every failure says why |
| 81b11c7 | 1 | Test tooling: one module for hidden test instances (scripts/lib/instance.mjs) and scripts/agent/nn |
| 8f95cb7 | 1 | Release checks quit only their own instance, never another copy of the same build |
| f0c2225 | 1 | Count installs: the update feed moves to netnyahoo.com/appcast.xml |

## Batch status (after pushing 9405b5510)

Undecided by classification: 45 rows have a JS/Python module in a directory with a co-located test file (hunk reads still needed; mostly lib/instance, launchEnv, linux packaging, engine CI python, windows engine check_inputs). 39 rows have no testable module and are skip candidates on file type (PowerShell, Swift, C++/GN, YAML, patches, shell-only CI).

Not started: patches/ (45 candidates), engine/ (201 candidates).
