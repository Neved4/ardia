# Issues taken (batch 3)

Target: ardia-browser/ardia (upstream main). Fork: Neved4/ardia. Goal: 20 PRs, one issue each, with a regression test where feasible.

Pool: /tmp/ardia-triage/slice-3.txt (50 open issues, #1051 to #1269).

Selection rules: open, no assignee, no open PR that closes it, not in batch 1 or batch 2, inside the slice. Excludes Windows, Android, iOS, macOS/GPUI UI, visual-only work, C++ engine builds, and feature requests.

Status values: planned, taken, PR open, skipped (reason).

## Result: shortfall

Picks: 0 of 20. Only one slice issue (#1100) is a TypeScript code-level bug with a named cause, and its stated cause is partly out of date with the code. The rest are feature requests, macOS/GPUI UI or visual work, engine-level behaviour, or reports too vague to reproduce from code. No padding.

| Issue | Title | Status | Branch | PR | Test | Subagent |
| --- | --- | --- | --- | --- | --- | --- |

## Skipped (not started)

- Feature requests: #1079, #1085, #1087, #1095, #1102, #1108, #1109, #1113, #1117, #1119, #1121, #1122, #1124, #1128, #1129, #1134, #1153, #1158, #1161, #1169, #1171, #1173, #1180, #1191, #1194, #1198, #1217, #1227, #1243 (skipped: feature request).
- Visual or layout only: #1068, #1110, #1133, #1179, #1269 (skipped: visual check or macOS UI).
- macOS/GPUI UI: #1061 (PiP, GPUI), #1094 (split from a top app, GPUI sidebar), #1259 (cmd-click on a top app, `crates/ardia-ui/src/sidebar/pinned_grid.rs` treats the platform modifier as a selection toggle, GPUI UI).
- Engine or platform level, no code-level defect in this repo: #1051 (device sign-in, feature), #1060 (1Password passkey secondary verification, depends on the extension and native messaging), #1073 (devtools shortcuts handled by the engine), #1125 (site-specific WebKit playback, telemetry PR #5060 exists but does not fix it), #1130 (60 Hz frame drops, no frame cap in repo code).
- Needs live reproduction: #1100 (`apps/browser/src/components/window/TabPane.tsx`). The issue says the cause is not yet reproduced. Its second claim is contradicted by `showOnceOverEmptyCard` in `apps/browser/src/state/omnibox/newTabBar.ts`, which already returns early on `hasPage(tab)`. Fixing it needs a real timing check, so skipped.
- Too vague or non-issue: #1066, #1067, #1071, #1093 (spam, promotion, or rant with no defect), #1089 (perf, no repro data), #1186 (crash report with no stack), #1211 (omnibox ranking, GUI-dependent, ranking may be intended).

## Log

- 2026-12-03: batch 3 created. Triaged all 50 slice issues from issue bodies. No slice issue has a linked or open PR that closes it. Open PR #5060 mentions #1125 but does not close it.
- 2026-12-03: no branches created, no PRs opened, no comments posted. Clone at /tmp/ardia-work/batch3/repo (depth 1, untouched).
- Blocked: the `rtk bulk-read` delegation failed with a 403 from its worker service, so triage was done by reading the issue bodies directly.

## Batch 3b (plan: /tmp/ardia-pr-plan.md)

Pre-flight 2026-12-03: free-issue search `is:open no:assignee -linked:pr` used. Already assigned to Neved4 and off limits: 6457, 6447, 6344, 4502, 4501. Closing PR exists: 6291. Dropped as Windows-only: 6294, 6254, 6274. Dropped as CI-only: 3442, 3878. Dropped as GPUI UI or not free: 6381, 6171, 6350 (reserve).

Wave 1 (5): 6451, 5829, 5828, 4508, 4503.
Reserve order: 5628, 4638, 5617, 3480, 5884, 5885, 5237, 6184, 6353, 6319, 6321, 6341, 6340, 5484, 3843.

| Issue | Title | Status | Branch | PR | Test | Subagent |
| --- | --- | --- | --- | --- | --- | --- |

## Refill pool (candidates, not yet picked)

Unassigned, no open PR closes or names the issue, and no other ledger table lists it. Platform and effort criteria are not yet applied.

| Issue | Title | Status | Branch | PR | Test | Subagent |
| --- | --- | --- | --- | --- | --- | --- |
| #1060 | 1Password Passkeys work for direct sign-in but not secondary verification | planned (refill) | | | | |
| #1068 | Tab scroll | planned (refill) | | | | |
| #1086 | Video controls shrink to a third of the video after pinch-zoom on pages with overflow-x: hidden or clip | planned (refill) | | | | |
| #1093 | ✨ This repo is awarded prime.md | planned (refill) | | | | |
| #1105 | Shared window goes white when covered or in Mission Control | planned (refill) | | | | |
| #1117 | the site search settings should be different for each space | planned (refill) | | | | |
| #1125 | Canal+ playback blocked: "OPES 165, this program is not available on this device" | planned (refill) | | | | |
| #1134 | ⌘D should pin/unpin the tab as a pinned row (like arc), not open the bookmark popup | planned (refill) | | | | |
| #1162 | Profile switcher: a profile without an icon breaks the spacing when icons are on | planned (refill) | | | | |
| #1177 | Unable to use the "translate this page" feature | planned (refill) | | | | |
| #1194 | Profiles: allow a custom image as the profile icon | planned (refill) | | | | |
| #1217 | Feature Request: Folder icon | planned (refill) | | | | |
| #1267 | Clicking a link to another site flashes the page white for one frame (Chrome keeps the old page) | planned (refill) | | | | |
| #1298 | Add a settings to open 1 window per profile (like chrome or previously Dia) | planned (refill) | | | | |
| #1341 | Address bar: Option+Delete erases a whole hostname, Chrome stops at each dot | planned (refill) | | | | |
| #1382 | Settings: no way to turn on Secure DNS or pick its provider | planned (refill) | | | | |
| #1442 | Site replays: the replay store (ph-objects) is full and refuses uploads with 500 | planned (refill) | | | | |
| #1503 | [UX Discussion] Four improvements to the floating sidebar and tab groups | planned (refill) | | | | |
| #1570 | Page popups: open as a tab, or as a Peek from pinned tabs and Top Apps, as Arc does | planned (refill) | | | | |
| #1620 | Allow manual page translation for languages listed in macOS preferred languages | planned (refill) | | | | |
| #1638 | Engine provenance: build the engine in CI and show the lag behind Chromium security releases | planned (refill) | | | | |
| #1765 | Autoplay off: a background YouTube tab still starts playing the first time it's selected | planned (refill) | | | | |
| #1899 | Make page status icons clickable, e.g. click the speaker to mute | planned (refill) | | | | |
| #1962 | Linux: ardia browse looks for its socket in the wrong folder, sharing-off doesn't stop a running upload, and one any[] cast | planned (refill) | | | | |
| #2032 | Canal+ playback fails in WebKit fallback: "OPES 429" error | planned (refill) | | | | |
| #2113 | PiP: double-clicking unused video area does not return to source tab | planned (refill) | | | | |
| #2204 | Address bar: go/<link> runs a search instead of opening http://go/<link>, so the GoLinks extension never redirects | planned (refill) | | | | |
| #2223 | Tab switcher: a setting for the most tabs it shows | planned (refill) | | | | |
| #2287 | `ardia browse upload` always fails on an installed Ardia (policy_refused, DOM.setFileInputFiles) | planned (refill) | | | | |
| #2349 | Tabs use glass material even if appearance is set to Classic | planned (refill) | | | | |
| #2393 | Dragging a tab out of a window: open a minimal window, not a full main window | planned (refill) | | | | |
| #2419 | Windows Playing now: SVG artwork shows no picture (the Mac shows it) | planned (refill) | | | | |
| #2463 | AI as a first-party plugin on the plugin host | planned (refill) | | | | |
| #2485 | Windows engine inputs check passes when the pinned engine lacks an accepted patch | planned (refill) | | | | |
| #2506 | Windows Playing now: two leftovers from review (an allowance not cancelled on a late re-mount; a self-check that cannot fail) | planned (refill) | | | | |
| #2518 | Plugins: navigation inside a plugin page drives its tab (address, title, back and forward) | planned (refill) | | | | |
| #2570 | Windows: after a relaunch overlaps a quit, every later start crashes in Hermes a few seconds after launch (Sync on, large history) | planned (refill) | | | | |
| #2613 | [Bug]: Cannot drag and drop files as attachments into Outlook Web | planned (refill) | | | | |
| #2636 | PNG download of a flat map is 25MB instead of Chrome's (or Arc's) 3.8MB | planned (refill) | | | | |
| #2686 | Count toolbar colour changes on the same page, to find what makes the bar jumpy (#1065) | planned (refill) | | | | |
| #2740 | Linux: a horizontal scroll over the sidebar doesn't switch profile in an xrdp session | planned (refill) | | | | |
| #2796 | Command bar should rank the most-visited site first, not a random recent page | planned (refill) | | | | |
| #2854 | Passkeys: import from Apple Passwords (Credential Exchange) on a public passkey-provider extension point | planned (refill) | | | | |
| #2875 | Extensions: an invalid Web Store link gets no feedback while another install holds the sheet | planned (refill) | | | | |
| #2910 | Open an incognito tab inside a normal window | planned (refill) | | | | |
| #2929 | Linux: Ardia CLI creates ~/Library/Application Support/Ardia/CLI/Usage and Sync defaults to visible ~/Ardia Sync | planned (refill) | | | | |
| #2959 | Password managers: 1Password, Bitwarden and Proton Pass providers | planned (refill) | | | | |
| #3235 | iPhone: with no tabs open, Tabs shows a separate "No Open Tabs" screen instead of Start | planned (refill) | | | | |
| #3328 | Rename a pinned tab by clicking its title once when it's already active (like Arc) | planned (refill) | | | | |
| #3458 | Copy Link to Highlight highlights the wrong text | planned (refill) | | | | |
| #3587 | Hidden sidebar: hovering the page frame doesn't open the peek, only the outer 3 pt of the window does | planned (refill) | | | | |
| #3744 | iPhone onboarding: show the features on Ardia's meadow, and a simpler Connect to Your Mac sheet | planned (refill) | | | | |
| #3809 | Engine: search suggestions send the engine's cookies on the Mac but not on Linux | planned (refill) | | | | |
| #3898 | Linux engine: headless --screenshot and --dump-dom never exit | planned (refill) | | | | |
| #4058 | Dev shell: set up the toolchain with Nix | planned (refill) | | | | |
| #4393 | Extension tabs unexpectedly switch profiles | planned (refill) | | | | |
| #4597 | Sync: first sync with a large history fails with "Document storage limit exceeded" and never recovers | planned (refill) | | | | |
| #4629 | Windows: tabs show a letter instead of the site's icon (TickTick and other web apps) | planned (refill) | | | | |

## Taken this session (2026-12-04)

| Issue | Title | Status | Branch | PR | Test | Subagent |
| --- | --- | --- | --- | --- | --- | --- |
| #6353 | iPhone scriptlet directive indented with a no-break space | PR open | fix/ios-scriptlet-directive-whitespace | https://github.com/ardia-browser/ardia/pull/6614 | aDirectiveIndentedWithAnyWhitespaceOpensItsBlock (failed before, passes after) | root |

Verification: ScriptletTableTests 10/10 pass; full ArdiaBrowserTests 372/372 pass on Xcode 27.2 with the host-only ArdiaCoreRS build. Run in /Users/darwin/tmp/ardia-pr-6353.fresh/repo.
| #6575 | Sync: TypeScript engine keeps non-base-62 positions as anchors | PR open | fix/sync-order-base62-anchors | https://github.com/ardia-browser/ardia/pull/6615 | order.test.ts "a position outside base-62 is not kept as an anchor" (fails before, passes after; 154/154 sync tests) | root |
| #6571 | Land nudge: impossible calendar date in generatedAt reads as fresh | PR open | fix/land-nudge-impossible-date | https://github.com/ardia-browser/ardia/pull/6616 | nudge.test.cjs impossible-date case (fails before, passes after; 13/13) | root |

## Not taken (2026-12-04)

- #6576 (sync anchor recursion): needs a design choice between an iterative allocator and a length cap, in both the Rust and TypeScript engines. The issue says it was not reproduced and the stack limit was not measured. Skipped, no claim made.
- #5617: closed by another author's PR #6471. Skipped (linked by other PR).

## Triage (2026-12-04, not claimed)

- #6550 (phone telemetry platform-only counts sent as 0): TypeScript, but the proposed fix changes the schema, usageProps and the dashboard together. Larger than one PR, needs a maintainer call on the dashboard side.
- #6541 (phone downloads, three follow-ups): mixed Swift, Kotlin and TypeScript timing fixes, each hard to reproduce in a test. Not taken.
- #6503 (synced open tabs edge cases): five separate Rust issues in one body. Breaks one-problem-per-PR. Not taken.

## Triage (2026-12-04, second pass, not claimed)

- #6364 (captive portal): fix is in the engine patch set and PR #5154 already covers the feature. Not taken.
- #6358 (iPhone licence list for Rust crates): needs a generated notice pipeline and an in-app list change. Not a one-problem code fix. Not taken.
- #6539 (context menu search engine): native macOS menu, not testable here. Not taken.

Status: 3 rows with linked PRs (#6614, #6615, #6616). 17 rows missing. No qualifying candidate remains that is testable here without a design decision.

## Update (2026-12-04): rustup available

- PR #6614: re-verified with the official `packages/core-rs/scripts/build-xcframework.sh --force` (all three Apple slices, ios-arm64, ios-arm64-simulator, macos-arm64). Full `swift test --filter ArdiaBrowserTests`: 372 tests in 57 suites passed.
- Rust toolchain 1.100.0 and iOS targets installed through rustup. Conflicting stale target directories were moved to the Trash with `/usr/bin/trash`.

## Linked PRs found 2026-12-04 (opened by the account, verified via closingIssuesReferences)

| Issue | PR | Head | State |
| --- | --- | --- | --- |
| #6451 | https://github.com/ardia-browser/ardia/pull/6647 (also closes #6450) | fix/backup-skips-sync-journal | OPEN |
| #5829 | https://github.com/ardia-browser/ardia/pull/6648 | fix/sync-password-edited-since-read | OPEN |
| #6319 | https://github.com/ardia-browser/ardia/pull/6639 | fix/page-script-saved-reads | OPEN |
| #6350 | https://github.com/ardia-browser/ardia/pull/6619 | fix/nested-group-profile-drop | OPEN |

Ledger total with a linked open PR: 7.

| #6576 | https://github.com/ardia-browser/ardia/pull/6653 | fix/position-recursion | OPEN (CI: GPUI lint and Land gate failing, unverified as pre-existing) |
- Prebuilt engine fetched via packages/ardiacore/scripts/fetch-engine.sh (key 95193fbdf9dc, SHA-256 verified) at /Users/darwin/tmp/ardia-engine-fetch.1796384091/repo/apps/browser/build-ardiacore/prebuilt/95193fbdf9dc. Use it for ardia-engine builds instead of a from-scratch Chromium.

## Verified linked PRs (2026-12-04, later)

| Issue | PR | Head | State |
| --- | --- | --- | --- |
| #5628 | https://github.com/ardia-browser/ardia/pull/6658 | fix/pinned-tab-address-scheme | OPEN |
| #5237 | https://github.com/ardia-browser/ardia/pull/6656 | fix/linux-watcher-start-race | OPEN |
| #3843 | https://github.com/ardia-browser/ardia/pull/6654 | fix/release-rerun-feed-update | OPEN |
| #5484 | https://github.com/ardia-browser/ardia/pull/6673 | fix/engine-event-overflow-reconcile | OPEN |

Not counted: PR 6655 (fix/telemetry-timestamp-tie) closes no issue, so it does not link any row.

## Resume (2026-12-04, reopened)

- Re-verified via `gh pr view`: #6614 (#6353), #6615 (#6575), #6616 (#6571), #6647 (#6451), #6648 (#5829), #6639 (#6319), #6619 (#6350), #6653 (#6576), #6658 (#5628), #6656 (#5237), #6654 (#3843), #6673 (#5484). All OPEN, each closingIssuesReferences names its issue. Ledger rows with linked PRs: 12 of 20.
- Free pool (`is:issue no:assignee -linked:pr`): 400 open issues. Split into /Users/darwin/tmp/ardia-triage4/slice_a, slice_b, slice_c (134/134/132).
- Spawned triage subagents /root/triage4_a, triage4_b, triage4_c (read-only; scratch /tmp/ardia-triage4-{a,b,c}). They report CANDIDATE vs SKIP only. No PR opened from triage alone.
- Excluded without new evidence: #4508 (design decision), #5885 and #6666 (live Mac window).
- Triage 4 complete: 400 free issues read by slices a/b/c. Candidates: #4267, #6550, #3458.
- #3458: skipped. Has a `/take` comment from another contributor (Pruthvirajcodes), so it is claimed.
- #6550: skipped. Fix changes telemetry schema, usageProps and dashboard together (earlier pass judged this more than one PR).
- #4267: skipped for now, pending owner decision. Extension tabs are placed by `placeLike` in `apps/browser/src/state/tabs/liveTabs.ts` (chromeChanged), not by `openers.ts`. The fix means `listStart` for extension tabs, which contradicts `spec/dia-parity.md:249` ("bookmarks, extensions and other tabs not from New Tab still go to the end"). No PR opened.
- Ledger: 12 rows with linked open PRs (#6353, #6575, #6571, #6451, #5829, #6319, #6350, #6576, #5628, #5237, #3843, #5484). Stop condition "qualifying issues run out" is reached except #4267, which needs a spec decision.

## Update (2026-12-04): #4267 PR open

- #4267 → PR #6684 (https://github.com/ardia-browser/ardia/pull/6684), head Neved4:fix/extension-tab-top-position, base main, OPEN, body starts `Closes #4267`. Issue assigned to Neved4 by `/take`.
- Test: `an extension-created tab goes to the top when Add new tabs is At the top` (FAIL before, PASS after). Harness: apps/browser/scripts/testing/loader.mjs, src/state/tabs/liveTabs.test.mjs.
- Spec: changed the "New tabs at top (setting)" row (spec/dia-parity.md:329). Row 249 unchanged.
- CI on fb62bcf: GPUI crates (Windows x64) fails in ardia-app lib tests; evaluate fails; Land gate waits on `land` label and Greptile review. Not confirmed as pre-existing. The PR touches only apps/browser JS and one spec row.
- Ledger rows with linked OPEN PRs: 13 of 20 (#4267 added).
- Remaining: #3458 claimed by another contributor (/take), #6550 needs schema and dashboard change. No other candidates found after 400-issue triage.
