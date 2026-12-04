# Issues taken (batch 5)

Target: ardia-browser/ardia (upstream main). Fork: Neved4/ardia. Goal: 20 PRs, one issue each, with a regression test where feasible.

Pool: /tmp/ardia-triage/slice-5.txt (50 open issues). Pre-flight (2026-12-03): all 50 open, none assigned. Checked against /tmp/issues-taken1.md and /tmp/issues-taken2.md: no overlap.

Selection rules: a concrete code-level defect reproducible by reading the code, with a test where feasible. Skip features, visual-only work, macOS/GPUI UI that needs a visual check, Windows, Android, iOS, engine C++ builds, and issues with an open PR that closes them.

Status values: planned, taken, PR open, skipped (reason).

Result: 1 of 20 qualifies. The repo has moved to the Rust GPUI app (crates/), and apps/linux is gone, so most of the slice's Linux reports no longer map to code. Recorded as a shortfall, not padded.

| Issue | Title | Status | Branch | PR | Test | Subagent |
| --- | --- | --- | --- | --- | --- | --- |
| #2644 | Unread badge: Gmail's count isn't read when Gmail isn't in English | PR open | fix/gmail-unread-any-language | https://github.com/ardia-browser/ardia/pull/6463 | crates/ardia-state/src/unread.rs `gmail_counts_read_in_every_interface_language` (fails before, passes after; 13 unread tests pass) | batch5 |
| #6350 | Nested group drop order | skipped: linked by PR #6619 (OPEN, not ours). Our test-only work sits in /Users/darwin/tmp/ardia-pr-6350.aHkE, no PR opened | fix/nested-group-drop-order | - | - | batch5 |
| #5829 | Sync password delete after edit | skipped: Rust crate already uses ac_passwords_remove_synced (passwords.rs:439, test at 1192-1261). Bug sits in the TS adapter (apps/browser/src/state/sync/adapters.ts:274) and the Linux, Windows and Swift hosts, which need a non-Rust platform check | - | - | - | pr_5829 |
| #4638 | Sync Recreate Folder half-made folder | skipped: Rust recreate path already exclusive (vault.rs, RENAME_EXCL, test at creating_in_a_new_folder_refuses...). Defect is in engine/ardiacore-linux ac_linux_sync_vault.cc and the Windows engine, which need Linux or Windows builds | - | - | - | pr_4638 |
| #4508 | Sync snapshots include cached data from turned-off types | in progress: blocked on shared cargo lock, failing test not yet captured. Test drafted at /Users/darwin/tmp/ardia-pr-4508.Y5J9 | fix/sync-snapshot-disabled-types | - | a_snapshot_leaves_out_the_bookmarks_of_a_type_turned_off (uncommitted) | pr_4508 |
| #5628 | GPUI sync: pinned tab address taken with any scheme | PR open | fix/pinned-tab-address-scheme | https://github.com/ardia-browser/ardia/pull/6658 | opened by pr_5628 agent; body starts Closes #5628 | pr_5628 |
| #5885 | CLI browse open 0x0 viewport | skipped: needs a live macOS GPUI app to verify layout; mock engine has no layout, so a Rust test would only cover refusal logic. Candidate code: crates/ardia-app/src/control_ops/offscreen.rs shown(). Issue's set viewport handler is not in this tree | fix/cli-open-viewport | - | - | pr_5885 |
| #846 | Command bar can't find recently visited page by title | PR open | fix/command-bar-history-title | https://github.com/ardia-browser/ardia/pull/6695 | a_title_chromium_reports_for_a_visited_page_reaches_the_command_bar_history (fails on main with left Some(""), passes with fix) | pr_846_b |

## Skipped (not started)

- Features or design requests: #2222, #2223, #2314, #2393, #2404, #2461, #2463, #2473, #2475, #2493, #2516, #2517, #2518, #2567, #2576, #2626, #2703, #2745, #2812, #2854, #2908, #2910, #2922 (restores a removed Settings toggle, GPUI UI), #2948, #2949 (gated on coordination go), #2959, #3167.
- Visual or macOS/GPUI UI needing a visual check: #2349, #2433, #2686, #2727, #3204 (macOS media keys).
- Engine C++ build or engine code: #2634, #2866, #2872, #2622 (Chromium focus path suspected; not confirmed from code).
- Linux code no longer in the tree (`apps/linux` absent): #2302, #2740, #2929.
- Needs live service or account, not reproducible from code: #2907 (site-specific), #2911 (Google Drive ordering looks right in `crates/ardia-state/src/live/documents.rs`).
- Not confirmed as a code defect: #2364 (no steps), #2728 (close focus path in `crates/ardia-state/src/actions/closing.rs` looked plausible but not reproduced), #2875 (invalid Web Store link: the control socket already answers with an error; the sheet path not traced), #2906 (auto-hide overrides are per-window by design; no repro steps), #2786 (Neutral follows `folderStyle` by design; owner decision).
- Grab bag, mostly Swift and Mac plugin host: #3256 (8 of 17 items are Swift or build scripts; too large for low effort).
- Overlaps the in-flight import work in PR #2916 (which closes #2898, not #2915): #2915.

## Log

- 2026-12-03: ledger created. Pre-flight passed for all 50 rows. One verified pick (#2644). Shortfall recorded.
- 2026-12-03: #2644 fixed in PR #6463 (branch fix/gmail-unread-any-language on Neved4/ardia). /take not run: the instructions forbid comments on issues.
- 2026-12-04: #6350 pre-flight found it already linked to PR #6619 (OPEN). Row marked skipped. No PR opened from this campaign for it.
- 2026-12-04: #5829 skipped by pr_5829 (no Rust repro, fix is in non-Rust hosts).
- 2026-12-04: #4638 skipped by pr_4638 (fix lives in non-Rust engines, unbuildable here).
- 2026-12-04: #4508 blocked on shared target lock. Not skipped. Retrying with a private CARGO_TARGET_DIR.
- 2026-12-04: #5628 PR #6658 verified (Neved4, base main, OPEN, body Closes #5628).
- 2026-12-04: #5885 skipped by pr_5885 (needs live macOS layout check).
- 2026-12-04: #846 PR #6695 opened. Pushed via fork remote (origin is upstream, no push access). Shared volume hit 100 percent; worker trashed only its own incremental cache.
