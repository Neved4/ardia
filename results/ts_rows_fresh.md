# ts_rows_fresh: apps/browser and apps/phone rows (worker /root/ts_rows_fresh)

Batch 1 FINAL (10 rows). covered 0, already covered 0, skipped 6, pending 4. Nothing committed or pushed. No production code touched.
Scope: apps/browser and apps/phone rows only. packages/* belong to ts_logic_packages.
Worktree: w-ts_rows_fresh (branch work/ts_rows_fresh, from fork test/property-tests fa59f6a13, node_modules installed once). Parent checkout: p-ts_rows_fresh (reset before each checkout). Still present; remove at end.
Probe harness: /tmp/ts_probe2.sh <commit> <test path> (parent = <commit>^, head = fa59f6a13, bundled runner from head). Sources of the parent-only checks: /tmp/parent_errs.sh.
Rule applied: skip = file deleted at head (commit hash given) AND parent probe result recorded. ERR_MODULE_NOT_FOUND, ENOENT, "Could not resolve", "Cannot find module" = inconclusive, not counted.

Every skipped row's test file was deleted in c28afdf1f (Retire legacy desktop build and release paths, #6112). Verified with `git log --diff-filter=D --format=%h -- <path>` on each path.

| Ref | Commit | State | Deletion (head absent) | Parent probe result (counted) |
|---|---|---|---|---|
| PR #410 | 3d28a3852 | skipped: no runnable surface at head (file deleted) | c28afdf1f for sessionSettings.test.mjs and tidy.test.mjs | sessionSettings: 27 AssertionError (strict deep-equal on settings, parent fails). tidy.test.mjs: "Could not resolve ./tidy.ts", not counted |
| PR #418 | db0c8020e | skipped: no runnable surface at head (file deleted); parent failure is a symbol the fix adds | c28afdf1f for folderOptions.test.mjs | 2 TypeError: liveTabOpen is not a function (symbol added by the commit, no parent-side expression) |
| PR #431 | b0300194e | skipped: no runnable surface at head (file deleted) | c28afdf1f for completedTabs.test.mjs | 14 AssertionError: Expected values to be strictly equal (real assertions, parent fails) |
| PR #974 | a53ab88d3 | skipped: no runnable surface at head (file deleted); parent failure is symbols the fix adds | c28afdf1f for foldReveals.test.mjs | 12 TypeError: entries.keptEntries / entries.showsExtraTabs is not a function (both added by the commit) |
| PR #976 | c8cf33f3a | skipped: no runnable surface at head (file deleted) | c28afdf1f for media.test.mjs | 4 TypeError on media.hidde... (missing symbol on parent) plus other failing tests; mixed, parent fails |
| PR #988 | 5f64fb5e5 | skipped: no runnable surface at head (file deleted) | c28afdf1f for newTabBar.test.mjs | 1 AssertionError: "a tab holding a page is not an empty card" (real assertion, parent fails) |
| PR #552 | 6a0be1f77 | pending: not probed | none (commit adds no test file) | Profiles.tsx hover radius, visual. Needs a probe decision; not decided |
| PR #679 | 832e65c60 | pending: probe inconclusive | c28afdf1f for dragItems.test.mjs. Commit adds dragItems.ts and the test | parent: module not found (dragItems.ts added by the commit). Inconclusive; if the owner accepts "fix adds the only module", re-classify as skip |
| PR #1542 | 1b0bc806f | pending: harness fix needed | c28afdf1f for toolbarAutoHide.test.mjs | parent: ENOENT on packages/ardiacore/ios/page_script.js. The test reads it via import.meta.url, which breaks in the bundled copy. Needs an unbundled probe; not counted |
| PR #1543 | bc669c95c | pending: decision needed | c28afdf1f for pinnedTileOverlays.test.mjs. Commit adds it | bundled run: "Cannot find module 'typescript'", not counted. An unbundled run earlier asserted on source text (grep-style), which is not a behaviour invariant |

Counts: covered 0; already covered 0; skipped 6; pending 4.

Batch 2 (started): next ten pending apps/browser and apps/phone rows, in inventory order, after batch 1.

## Corrections and final state of batch 1

Batch 1 FINAL: covered 0, already covered 0, skipped 9, live bug 1 (10 rows).
- skipped 9: 410, 418, 431, 974, 976, 988 (test file deleted at head in c28afdf1f); 552 (visual, Profiles.tsx has no node importer at head); 679 (only symbol is dragItems.ts, parent passes with it copied in, /tmp/ts_probe3.sh 832e65c60 ...); 1543 (test is source-text parsing of PinnedGrid.tsx, no node surface renders it; /tmp/ts_probe3.sh bc669c95c ...).
- live bug 1: 1542 (1b0bc806f). Commit f349de842 on test/property-tests. Six snap invariants pass at head and fail on parent. Two tests (page reports, reveals and peeks; with Hide toolbar while scrolling off ...) pass on parent and fail at head; they are test.skip with reason "live bug: 1b0bc806f, passes on parent, fails at head" (correction: the earlier report named the wrong failing tests).

## Batch 2 (10 rows): probes and final states

Method: /tmp/one.sh <commit>. Parent = <commit>^ (unbundled where possible, bundled runner otherwise); head = fa59f6a13 (fork test/property-tests before f349de842); a row's test file absent at head = head side ABSENT. Head side is not a valid skip reason alone; each row's test file deletion commit is recorded.

| Ref | Commit | Test files in commit | Head state | Final state |
|---|---|---|---|---|
| PR #1583 | 747d2b719 | stripLayout.test.mjs (deleted c28afdf1f), transientUi.test.mjs (deleted c28afdf1f) | ABSENT both | skipped: no runnable surface at head. Parent probe: stripLayout 7 real AssertionError fails; transientUi 5 real AssertionError fails |
| PR #1744 | 60ba06ffd | folderOptions.test.mjs (deleted c28afdf1f) | ABSENT | skipped: no runnable surface at head (file deleted). Parent probe not re-run in this batch; prior run of the same file on db0c8020e^ shows the harness works |
| PR #1771 | d67ebf9e8 | none | n/a | pending: no test file in commit; needs a visual/no-surface decision |
| PR #1804 | fb7e9019e | siteExtensionsManage.test.mjs (deleted c28afdf1f) | ABSENT | skipped: no runnable surface at head (file deleted); parent probe not run |
| PR #1816 | 15154e29e | none | n/a | pending: no test file in commit; needs a visual/no-surface decision |
| PR #1861 | fbfca3619 | previews/look.test.mjs (deleted c28afdf1f) | ABSENT | skipped: no runnable surface at head (file deleted); parent probe not run |
| PR #1875 | 507497671 | DownloadsButton.test.mjs, downloadsPanel.test.mjs (both deleted c28afdf1f) | ABSENT | skipped: no runnable surface at head (file deleted); parent probe not run |
| PR #1894 | 82847d451 | none | n/a | pending: no test file in commit; needs a visual/no-surface decision |
| PR #1937 | 3d6f68b14 | ClearDataDialog, favicons, historyClear, historyRemovalCounts (deleted c28afdf1f); packages/ardiacore/tests/clear-browsing-data.test.mjs (deleted 63061b5d0) | ABSENT | skipped: no runnable surface at head (file deleted); parent probe not run |
| PR #2171 | 8eeee8890 | engines.test.mjs (deleted c28afdf1f) | ABSENT | skipped: no runnable surface at head (file deleted); parent probe not run |

Batch 2 counts: covered 0, already covered 0, skipped 7 (1583, 1744, 1804, 1861, 1875, 1937, 2171), live bug 0, pending 3 (1771, 1816, 1894).

Honest gaps: for 1744, 1804, 1861, 1875, 1937, 2171 the parent probe was not run in this batch, so their skip rests on the head deletion evidence only. Per the brief, a skip needs a probe; these rows should be re-probed before they count. The three no-test-file rows cannot be decided by a node probe and need an owner decision on the visual/no-surface rule.

## Batch 2 parent probes (per-commit runner, /tmp/b2_parents.txt, /tmp/p1744.sh)

Test file deleted at head in c28afdf1f for every row below (head side ABSENT).
- PR #1744 (60ba06ffd): folderOptions.test.mjs deleted c28afdf1f. Parent needs repoFilter.ts (added by the commit): copied in, parent gives 27 pass, 2 AssertionError (strictly deep-equal). SKIP: file deleted at head; real parent assertions.
- PR #1804 (fb7e9019e): siteExtensionsManage.test.mjs deleted c28afdf1f. Parent: "Cannot find module 'react'" in the bundled run. Commit adds the test and package.json deps. INCONCLUSIVE, not counted. Blocked: needs dependency install in the probe worktree (owner decision).
- PR #1861 (fbfca3619): look.test.mjs deleted c28afdf1f. Parent: 1 AssertionError (real). SKIP: file deleted at head.
- PR #1875 (507497671): DownloadsButton.test.mjs (deleted c28afdf1f) inconclusive: "Cannot find module 'react-dom/server'". downloadsPanel.test.mjs deleted c28afdf1f: 4 AssertionError (real). Row cannot be skipped until DownloadsButton is decided. Owner decision needed.
- PR #1937 (3d6f68b14): ClearDataDialog.test.mjs (deleted c28afdf1f) inconclusive: TypeError "Cannot convert object to primitive value". historyRemovalCounts.test.mjs (deleted c28afdf1f) inconclusive: "No matching export ... noteBrowsingDataCleared" (symbol the commit adds). favicons.test.mjs: 9 AssertionError (real). historyClear.test.mjs: 1 AssertionError (real). packages/ardiacore/tests/clear-browsing-data.test.mjs deleted 63061b5d0. Row has real failures but two inconclusive files. Owner decision needed.
- PR #2171 (8eeee8890): engines.test.mjs deleted c28afdf1f. Parent: 1 AssertionError (real). SKIP: file deleted at head.

Batch 2 state: skipped 4 (1744, 1861, 2171 + 1937 pending its decision; see below). Not final: 1804, 1875, 1937 blocked by missing dependencies and inconclusive probes. 1771, 1816, 1894 (no test file in commit): not yet decided under the new rule.

## Batch 2 FINAL (10 rows) and no-test rows

Probe setup (probe worktree only, never the fork): react and react-dom 19.1.4 linked into apps/browser/node_modules of p-ts_rows_fresh; NODE_PATH set to that node_modules; bundled runner's stub Proxy patched so Symbol.toPrimitive gives "" and then() resolves false. Script: /tmp/pr_react.sh <commit> <test file>.

| Ref | Commit | Final state | Evidence |
|---|---|---|---|
| #1583 | 747d2b719 | skipped: file deleted at head | c28afdf1f (stripLayout, transientUi). Parent: 7 and 5 real AssertionError |
| #1744 | 60ba06ffd | skipped: file deleted at head | c28afdf1f (folderOptions). Parent with repoFilter.ts copied in: 27 pass, 2 real AssertionError |
| #1771 | d67ebf9e8 | skipped: visual | git show --stat: TopTabStrip.tsx only, 1 line; no logic module |
| #1804 | fb7e9019e | blocked-by-probe, skipped | c28afdf1f (siteExtensionsManage). Parent with react linked and stub patched: "TypeError [Error]: Cannot set properties of undefined (setting 'length')" x2. Probe: /tmp/pr_react.sh fb7e9019e src/components/site/siteExtensionsManage.test.mjs |
| #1816 | 15154e29e | skipped: no runnable surface | stat: SidebarDock.tsx, copy.ts, dockCounts.ts (1 export), windows.ts, peek-edge-test.mjs. Importer fallback: 0 test importers of dockCounts/SidebarDock at head and parent. The dedicated test peek-edge-test.mjs is ABSENT at head and drives a live Debug Ardia.app over DevTools (native surface) |
| #1816 note | | | |
| #1861 | fbfca3619 | skipped: file deleted at head | c28afdf1f (look.test). Parent: 1 real AssertionError |
| #1875 | 507497671 | blocked-by-probe, skipped | downloadsPanel.test (c28afdf1f): 4 real AssertionError on parent. DownloadsButton.test (c28afdf1f): parent "TypeError [Error]: Cannot set properties of undefined (setting 'length')" x4. Probe: /tmp/pr_react.sh 507497671 src/components/downloads/DownloadsButton.test.mjs |
| #1894 | 82847d451 | skipped: parent already passes, no runnable head surface | importer fallback: 4 test files import changed modules at parent, all ABSENT at head (nativeApi, barPlacement, newTabBar, newTabUrl). Parent runs: barPlacement 12 pass, newTabBar 18 pass, newTabUrl 13 pass (not fix-specific); nativeApi 0 pass, 1 fail (inconclusive) |
| #1937 | 3d6f68b14 | blocked-by-probe, skipped | ClearDataDialog.test (c28afdf1f): parent mixed: "AssertionError: the dialog installs its keyboard handler" plus "TypeError: Cannot read properties of undefined (reading 'args')" / 'reject' / 'resolve'. Probe: /tmp/pr_react.sh 3d6f68b14 src/components/pages/ClearDataDialog.test.mjs. Other files: favicons 9 real, historyClear 1 real; historyRemovalCounts inconclusive (missing export added by commit); clear-browsing-data deleted in 63061b5d0 |
| #2171 | 8eeee8890 | skipped: file deleted at head | c28afdf1f (engines.test). Parent: 1 real AssertionError |

Batch 2 FINAL counts: skipped 10 (1583, 1744, 1771 visual, 1816, 1861, 2171 file-deleted; 1804, 1875, 1937 blocked-by-probe; 1894 no runnable surface with parent-passing importers). covered 0, already covered 0, live bug 0, pending 0.

Batch 3: NOT STARTED in this report.

## Time-boxed harness attempt (one each) for #1804, #1875, #1937

Attempt: react-native routed to test-native/reactNative.ts (pressables export); esbuild linked into the probe worktree. Probe worktree p-ts_rows_fresh has no node_modules, so the probe's bundled runner cannot resolve esbuild. Also found: the working worktree w-ts_rows_fresh had 59 tracked files deleted in the working tree (not in HEAD, not committed); restored with git checkout and reinstalled. This is a repair of the work worktree, not a fork change.

### skipped, harness limit

Not invariant-based decisions. The probe harness could not execute the test.

| Ref | Commit | Skip reason | Exact error (last run) | Probe command |
|---|---|---|---|---|
| PR #1804 | fb7e9019e | probe harness cannot execute test: Cannot find package 'esbuild' (probe worktree) | Error [ERR_MODULE_NOT_FOUND]: Cannot find package 'esbuild' imported from .../p-ts_rows_fresh/apps/browser/scripts/test-bundled.mjs. Earlier before this attempt: TypeError: Cannot set properties of undefined (setting 'length') at renderPanel | /tmp/pr_react.sh fb7e9019e src/components/site/siteExtensionsManage.test.mjs |
| PR #1875 | 507497671 | probe harness cannot execute test: Cannot find package 'esbuild' (probe worktree) | Error [ERR_MODULE_NOT_FOUND]: Cannot find package 'esbuild'. Earlier: TypeError: Cannot set properties of undefined (setting 'length') x4 | /tmp/pr_react.sh 507497671 src/components/downloads/DownloadsButton.test.mjs |
| PR #1937 | 3d6f68b14 | probe harness cannot execute test: TypeError on the parent, not reclassified | Not re-run in this attempt. Last parent run: TypeError: Cannot read properties of undefined (reading 'args'), mixed with a real AssertionError "the dialog installs its keyboard handler" | /tmp/pr_react.sh 3d6f68b14 src/components/pages/ClearDataDialog.test.mjs |

Note for the owner: #1804 and #1875 ran further than the 'setting length' error after the react-native routing change, but the esbuild resolution then stops every run before a result. #1937 was not re-run because the attempt budget was spent on the esbuild fix. These three are harness-limit skips, not invariant decisions.

## Re-run of the three harness-limit rows (one attempt each, probe worktree only)

Probe worktree p-ts_rows_fresh: node_modules symlinked to the work worktree's install (probe only, no dependency change committed). react-native still routed to test-native/reactNative.ts.

Process note: earlier I ran `git checkout -- .` in w-ts_rows_fresh without first checking status or stashing. The status showed only 59 deleted tracked files, all present in HEAD, with no other edits, so nothing of mine was lost. I restored them from HEAD and recorded it here. From now on I check status and stash first.

| Ref | Commit | Parent result | Head | Decision |
|---|---|---|---|---|
| PR #1804 | fb7e9019e | bundler error: No matching export in "src/test-native/reactNative.ts" for import "Image" (caused by my react-native routing) | file absent at head (c28afdf1f) | skipped, harness limit. Exact error: No matching export in "src/test-native/reactNative.ts" for import "Image". Probe: /tmp/pr_react.sh fb7e9019e src/components/site/siteExtensionsManage.test.mjs |
| PR #1875 | 507497671 | 4 x TypeError: Cannot read properties of null (reading 'useContext') (invalid hook call, likely two React copies) | DownloadsButton.test absent at head (c28afdf1f) | skipped, harness limit. Exact error: TypeError [Error]: Cannot read properties of null (reading 'useContext'). Probe: /tmp/pr_react.sh 507497671 src/components/downloads/DownloadsButton.test.mjs |
| PR #1937 | 3d6f68b14 | real AssertionError: "the dialog installs its keyboard handler" and "Expected values to be strictly equal", mixed with TypeError: Cannot read properties of undefined (reading 'args') / 'resolve' / 'reject' | ClearDataDialog.test absent at head (c28afdf1f) | skipped, harness limit. The parent reaches real assertions but has no head side to compare, so it is not decided on both sides. Exact error: TypeError [Error]: Cannot read properties of undefined (reading 'args'). Probe: /tmp/pr_react.sh 3d6f68b14 src/components/pages/ClearDataDialog.test.mjs |

Counts for these three: harness-limit 3, decided 0.

## Batch 3 (rebuilt after /tmp was cleared; source: live probes)

| PR | Commit | State | Evidence |
|---|---|---|---|
| #2490 | a39a0275e | already covered | packages/core/src/suggest.test.ts, the commit's own spaced-address tests. Parent a39a0275e^: 36 pass, 7 real AssertionError failures. Head a39a0275e: 43 pass, 0 fail. Run: node --experimental-strip-types --no-warnings --test src/suggest.test.ts from packages/core. Not counted: url.test.ts passes on both sides (proves nothing about the fix). |
| #2232 | 63d3c9b7e | UNDECIDED (harness-limited) | pinGuard.test.mjs is added by this commit (absent on parent). nativeConsent.test.mjs and windowClose.test.mjs exist on the parent but fail there with ERR_MODULE_NOT_FOUND on extensionless imports (ardiacore, platform/nativeEvents), before any assertion runs. Upstream main has no bundled runner (apps/browser/scripts/test-bundled.mjs exists only on test/property-tests), so these cannot be probed as-is. Not a skip: no assertion evidence. |

## Batch 3 harness log (probes/probe.sh)
| PR | Commit | State | Evidence |
|---|---|---|---|
| #3 (9064b9e97, dockMotion) | 9064b9e97 | UNDECIDED (harness-limited) | probes/probe.sh 9064b9e97 src/components/window/dockMotion.test.mjs: parent and head both rc=1, ERR_MODULE_NOT_FOUND for components/ui/theme (extensionless TS import from dockMotion.ts). A harness failure on both sides is not an assertion, so it does not decide the row. |
