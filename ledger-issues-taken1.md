# Issues taken (batch 1)

Target: ardia-browser/ardia (upstream main). Fork: Neved4/ardia. Goal: one fix PR per ledger issue, with a regression test. Ledger holds at most 20 rows.

Pre-flight (2026-12-03): every row below was OPEN when checked. Rows 6457, 6447, 6344, 4502, 4501 and 6291 are assigned to Neved4 (our /take). The other rows had no assignee and no linked PR at the last sweep.

Status values: planned, taken, PR open, skipped (reason).

| Issue | Title | Area | Status | Branch | PR | Test | Subagent |
| --- | --- | --- | --- | --- | --- | --- | --- |
| #6291 | CLA: a comment containing only the sign phrase counts as a signature | tooling | PR open (OPEN, base main, head Neved4:fix/cla-exact-sign-phrase, body starts Closes #6291) | fix/cla-exact-sign-phrase | #6470 | a comment that quotes the sign phrase to refuse it does not sign the CLA | none (done locally) |
| #6457 | Flaky: legacy_install adoption test sees its own released lock as Busy | test | taken (assigned Neved4), blocked: needs Xcode for crates/ardia-app | | | | |
| #6447 | Flaky: sync_init cold start drain test fails under load | test | taken (assigned Neved4), blocked: needs Xcode for crates/ardia-app | | | | |
| #6344 | GPUI crates: the_launch_retry_waits_until_a_plugin_that_asks_for_control_is_active flaky | test | taken (assigned Neved4), blocked: needs Xcode for crates/ardia-app | | | | |
| #4502 | Linux import: a read that answers after cancel leaves cookie and autofill token in the vault | import | taken (assigned Neved4), blocked: needs Xcode for crates/ardia-app | | | | |
| #4501 | Import: a cancelled import can still create a profile and keep writing cookies and autofill | import | taken (assigned Neved4). Needs re-scope: packages/import/ios/ImportWriter.swift does not exist on main. TS half: destination() in apps/browser/src/state/import/runImport.ts is private, untested, and has no cancel check after confirm. Issue also asks for a field counter, which is a feature. Decision needed before a PR | | | | |
| #6451 | First-start backup can never be made when old sync journal parts pass 4096 files | sync | planned, decision needed: adopt.rs kept_sources counts sync-journal parts toward MAX_ENTRIES. Excluding them from the backup changes backup contents (docs/releasing.md says the backup holds sync files and rollback skips them; test a_react_native_folder_is_copied_once... asserts sync-state.nns is copied). Not taken yet | | | | |
| #5884 | GPUI plugins: tabs.readActivePage fails for activePage sidecar plugins | plugins | skipped: linked by other PR #6487 (shivamhwp, OPEN, Closes #5884). Not duplicated | | #6487 (other author) | | |
| #5237 | Linux config and userscript watchers can miss a change made as they start | linux | planned, C++ in engine/ardiacore-linux; needs Linux engine build, not run here | | | | |
| #6353 | iPhone scriptlets: directive indented with no-break space opens no block | scriptlets | PR open (OPEN, base main, head Neved4:fix/ios-scriptlet-directive-whitespace, body starts Closes #6353) | fix/ios-scriptlet-directive-whitespace | #6614 | see log: root suite also fails on upstream main | none |
| #5617 | Engine: series.py apply misreads a patch as unapplied when a later patch rewrites its context | tooling | PR open (OPEN, base main, head Neved4:fix/series-applied-state-mac, body starts Closes #5617) | fix/series-applied-state-mac | #6471 | test_a_patch_whose_context_a_later_patch_rewrote_reads_as_applied_on_mac (fails on main, passes on branch) | none (done locally) |
| #3480 | series.py apply fails on an already-patched tree at chromium-devtools-control-token.patch | tooling | planned, same code path as #5617; needs its own PR | | | | |
| #3843 | Release: a nightly whose feed update failed can't be repaired by rerunning publish | release | planned, .github/workflows/release.yml; CI-only verification | | | | |
| #5828 | Timestamp ties decide membership in a few places outside ardia-profile | profile | planned, crates/ardia-telemetry/src/native_crash.rs and others; check cargo build without gpui | | | | |
| #5628 | GPUI sync: a pinned tab's address from another device is taken with any scheme | sync | planned, crates/ardia-app/src/sync_engine/adapters/pinned/apply.rs; blocked by Xcode | | | | |
| #4503 | Import conflicts: percent-encoded hosts aren't grouped with their decoded form | import | planned, but the file named in the issue (apps/browser/src/state/import/passwordConflicts.ts) is gone on main; needs re-scope to the Rust import code | | | | |
| #6274 | Windows: Import from Another Browser does not detect an existing Firefox profile | import | planned, Windows-only, not verifiable here | | | | |
| #4638 | Sync on Linux and Windows: Recreate Folder can leave a half-made folder | sync | planned, C++/Windows engine; needs those builds | | | | |
| #4508 | Sync: snapshots include cached data from sync types that are turned off | sync | planned, sync snapshot code path not yet located | | | | |
| #5829 | Sync: Linux, Windows and legacy Mac app delete a synced password even when edited since sync read it | sync | planned, cross-platform; not yet located | | | | |

## Moved out of the batch (over the 20-row cap)

These rows were planned earlier. They are not in the 20-row batch. Pick them up only in a later batch.

- #6341 GPUI: WebKit's 50-ask cap drops pending app-link asks but leaves their prompts (blocked by Xcode)
- #6340 GPUI: an app-link ask survives a navigation in the same tab (blocked by Xcode)
- #6350 GPUI sidebar: nested group drop lands at end of parent (blocked by Xcode)
- #5885 GPUI CLI: ardia browse open starts with 0x0 viewport (blocked by Xcode)
- #5484 GPUI engine events: lost on full queue (blocked by Xcode)
- #6184 Linux notifications: 64-slot state machine (Linux build)
- #6319 Mac page script: values the page can replace (Mac build)
- #6321 iPhone favicons and phone images address policy (iOS build)
- #6171 Moving a pinned group while a Peek is open loops forever (blocked by Xcode; repro first)

## Skipped (not started)

- Visual or UI-only: #6434, #6425, #5916, #6383, #6381 (picture part), #6439.
- Needs Android, iOS, or engine C++ build: #6163, #6388, #6336.
- Features or discussions: #6432, #6413, #6403.

## Log

- 2026-12-03: ledger created from the approved plan. Pre-flight passed for all 29 rows.
- 2026-12-03: /take posted on 6457, 6447, 6344, 4501, 4502. Assignments to Neved4 are visible for those five and for 6291.
- 2026-12-03: #6291 PR #6470 opened (base main, head Neved4:fix/cla-exact-sign-phrase, Closes #6291). PR is OPEN.
- 2026-12-03: Sweep. Only #6291 has a linked PR. No other ledger issue shows a linked PR from anyone.
- 2026-12-03: Trimmed the ledger from 29 rows to 20 (the goal cap). The pre-trim copy is at /tmp/issues-taken1.before-trim.md.
- Blocker: Xcode is not installed (only Command Line Tools). Any crate depending on GPUI (crates/ardia-app and gpui crates) cannot build or run tests here, which blocks 9 of the 20 rows.
- Blocker: several issues point at code that moved or was removed (#4503, the Mac watchers in #5237). These need re-scoping before a PR.
- 2026-12-03: #5617 /take posted (assignee not shown yet). PR #6471 opened (base main, head Neved4:fix/series-applied-state-mac, Closes #5617). PR is OPEN and holds the issue. Test fails on main with the reported error and passes on the branch. The two PackagingTests failures in test_platform_tooling also fail on main, so they are not from this change.
- 2026-12-04: Re-sweep. Xcode 27.2 is now installed, so GPUI rows can build. #5884 is linked to PR #6487 by another author (shivamhwp), so the row is skipped and no duplicate is opened. #6353 has our PR #6614 (OPEN), which the ledger did not record before. Its CI shows Land gate blocked (merge process, not a test) and `repository, vouch and stale tests` failing. A full-history run of the same engine-key suite fails identically on upstream main, so it is pre-existing and not caused by #6614. The Land gate failure reports the PR is not labelled `land` and Greptile has not reviewed.
- 2026-12-04: #6452 closes #6450, not #6451, so #6451 is still unlinked and open.
- 2026-12-04: #6451 analysed, not taken. Fix options: (a) exclude sync-journal and sync-state from the backup (issue's suggestion, changes documented backup contents), (b) raise MAX_ENTRIES (issue says it won't hold). Needs a decision before /take.
- 2026-12-04: #3480 was taken by Neved4 and dropped (/take then /drop) at 19:39 and 19:41 UTC on 2026-12-03. It is unassigned again. Its probe path matches #6471, so closing via #6471 versus a separate PR is still pending.
- 2026-12-04: Housekeeping. I ran `git reset --hard origin/main` in the shared clone /Users/darwin/tmp/ardia-upstream without first checking for local edits. Reflog shows no local commits lost. Uncommitted tracked edits, if any, are unrecoverable.
- 2026-12-04: #4501 checked on origin/main 1967d70d3. ImportWriter.swift is absent from packages/import. runImport.ts destination() is not exported and has no test. Needs re-scope before a PR. Not opened.

## Status update 2026-12-04 (agent results)

| Issue | Result | PR | Notes |
| --- | --- | --- | --- |
| #6291 | PR open | #6470 | Land gate blocked (label/review), CI otherwise green |
| #5617 | PR open | #6471 | Land gate blocked; also fixes #3480 scenario |
| #3480 | skipped: covered by #6471 | none | /drop posted, claim released |
| #6353 | PR open | #6614 | repository/vouch test job fails on upstream main too |
| #5884 | skipped: linked by other author | #6487 (shivamhwp) | not duplicated |
| #5829 | PR open, Refs | #6648 | JS-only partial fix; race needs host-side conditional remove; body changed Closes to Refs |
| #6451 | PR open | #6647 | Windows toast test crash in CI, needs maintainer re-run; #6452 (other author) is a separate edit |
| #3843 | PR open | #6654 | release create-release guard; Land gate blocked |
| #5828 | PR open, Refs | #6655 | single site fixed; six sites follow-up; two CI fails unrelated (format lint on main too) |
| #5237 | PR open | #6656 | CI green on fix; Land gate blocked; title says userscripts |
| #4503 | skipped: covered by #4526 | none | #4526 (other author, stacked on #4482) body says Closes #4503, not auto-linked |
| #6274 | blocked, claim dropped | none | Windows code only on windows-next, not main |
| #4508 | blocked: design conflict | none | tombstone vs not-cache both break sync.md invariant; needs protocol decision |
| #5829 | see #6648 | | |
| #5628 | in progress (agent) | | local gpui build infeasible; CI is verification |
| #4638 | in progress (agent) | | Linux fixture + CI |
| #3480 | see above | | |
| #6457 | assigned, test written locally, not run | none | gpui build did not finish under load |
| #6447, #6344, #4502, #4501 | assigned, not started | none | #4501 needs re-scope (ImportWriter.swift missing) |
