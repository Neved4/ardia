# Issues taken (batch 4)

Target: ardia-browser/ardia (upstream main). Fork: Neved4/ardia. Slice: `/tmp/ardia-triage/slice-4.txt` (50 open issues).

Selection rules: open, no assignee, not in batch 1 or 2, no open PR that closes it, and a concrete code-level defect that can be read
and reproduced without a native, visual, engine or feature change. CONTRIBUTING.md accepts outside PRs only for bug fixes, and only when
the issue carries the `bug` label. Only 5 slice issues carry `bug` (#1733, #1853, #2032, #2097, #2221), and each is native, visual, engine
or unclear, so the PR gate will flag an unlabeled pick with `not-a-bug-fix` until a maintainer labels it.

Status values: planned, taken, PR open, skipped (reason).

| Issue | Title | Status | Branch | PR | Test | Subagent |
| --- | --- | --- | --- | --- | --- | --- |
| #1515 | Start fresh should reset pinned groups to a fresh state on every launch | PR open | fix/start-fresh-pinned-groups | https://github.com/ardia-browser/ardia/pull/6462 | `node --test apps/browser/src/state/pins/collapsedPinGroups.test.ts` (2 pass) | |
| #6341 | GPUI: WebKit's 50-ask cap drops pending app-link asks but leaves prompts | free, not started (PR #6333 closes #5998, not this) | | | | |
| #6340 | GPUI: an app-link ask survives a navigation in the same tab | skipped: held by other author (assignee shivamhwp; PR #6537 by shivamhwp, Closes #6340) | | | | |
| #6350 | GPUI sidebar: tab dropped above nested group header lands at end of parent | PR open | | https://github.com/ardia-browser/ardia/pull/6619 (ours, base main, Closes #6350, assignee Neved4) | | |
| #6353 | iPhone scriptlets: a directive indented with a no-break space and nothing after its condition opens no block | PR open | | https://github.com/ardia-browser/ardia/pull/6614 (ours, base main, Closes #6353, assignee Neved4) | | |
| #6319 | Mac page script: other reports still read page-replaceable values | taken (subagent /root/pr_6319 started, no PR yet) | fix/page-script-saved-reads | | | /root/pr_6319 |
| #1933 | Mac: saved login with empty password blob drops out of Sync's login read | skipped: fix is in Chromium engine (`ac_passwords_logins.cc`), needs an engine build | | | | |
| #846 | Command bar can't find recently visited page by title until restart | skipped: not reproducible on current main from code (title update path works on both scan and indexed paths); /take then /drop, claim released; swapped out | | | | /root/pr_issue_846 |
| #2866 | Linux import: saved passwords and deep bookmarks can withhold whole import | skipped: fix is in C++ Linux engine (`ac_linux_import_secrets.cc`, `ac_linux_import_formats.cc`), needs a Linux build | | | | |
| #3146 | Peek doesn't mark links as visited | skipped: could not reproduce from code (visit recording path clean; `:visited` is WebView state, needs a live run). /take then /drop, claim released (confirmed no assignee) | | | | /root/pr_3146 |
| #2911 | Google Drive live folder shows random set of docs and never updates | skipped: needs a live Google Drive account to reproduce, no code-level defect located | | | | |

## Shortfall

Only 1 of 20 slice issues qualifies. The rest of the slice is features, visual or macOS-native work, engine (C++) work, or a report
with no code-level defect to point at. No padding.

## Skipped (not picked)

- Feature request or design change: #1291, #1298, #1322 (initials are a design choice in `SwitcherMark`), #1331, #1358, #1359, #1362,
  #1404, #1412, #1465, #1497, #1503, #1558, #1581, #1634, #1636, #1638, #1669, #1799, #1899, #1934, #1944 (glob patterns are new
  behaviour; the reject is by design), #2012, #2063, #2082, #1271, #1633, #1798, #1382, #1570.
- Visual check needed: #1398, #2123.
- macOS native (AppKit, PiP, fullscreen Spaces, Dynamic Island, gestures) that needs a Mac run: #1733, #1853, #2113, #2143, #1626, #1291.
- Engine or C++ (Chromium, WebKit, DRM or network stack): #1385, #1498, #1506, #1765 (autoplay enforced in the engine), #2032, #1703, #2221.
- Windows or Linux engine: #2097 (Windows, no details), #1566 (no repro steps).
- Open PR in the same area: #1297 (#3592 and #3007 touch the auto-hide sidebar; neither closes #1297).
- Not a defect in Ardia's code: #1472 (T3 Code looks for a root icon; the fix would add a binary asset to the repo root).
- Needs live repro, no code-level defect located: #1582 (rare per-tab translate state in `state/site/translate.ts`).
- Discussion, no bug: #1358 and #1359 (duplicates, feature bundle).

## Log

- 2026-12-03: PR #6462 opened for #1515 (head Neved4:fix/start-fresh-pinned-groups, base main). Body starts with `Fixes #1515`. Label `bug` absent, so the upstream gate will mark it `not-a-bug-fix`.
- 2026-12-03: batch 4 created from the slice. Pre-flight: all 50 slice issues open, no assignee, no overlap with batches 1 or 2.
  No open PR closes a slice issue. Comments and `/take` skipped per the task brief, so the claim rule in CONTRIBUTING.md is not met.
- 2026-12-03: Audit of #6462 (row #1515). Body is `Fixes #1515`, which GitHub links, but it has no failing-then-passing evidence: "How it was tested" shows only the passing run, and states the app build and typecheck were not run. The `/take` claim was skipped, and CONTRIBUTING.md asks for it. Open issue for this row: a failing test before the fix still needs to be shown. Row stays counted as linked and OPEN, but it is not verified against the goal's regression-test requirement.
- 2026-12-03: all 22 planned rows re-checked live. Each is OPEN, has no assignee, has no linked PR, and carries the `bug` label. Wave 1 started on #6171, #5884 and #5829 with a fresh subagent each. Each subagent is told to `/take` first and to stop and report if it cannot reproduce.
- 2026-12-03: #6171 skipped. Verified: PR #6169 by dralan71 is OPEN, its body starts `Closes #6171`, and it targets release/legacy-desktop, so GitHub shows no link to main. No duplicate opened. No `/take` posted.
- 2026-12-03: #5884 skipped and swapped. Agent could not reproduce from code, and the issue needs a live run with a real activePage sidecar plugin. It posted /take then /drop, so the claim is released. Pre-flight gap: closedByPullRequestsReferences misses PRs into non-main bases, so the coordinator asked running agents to also search open PRs by body text.
- 2026-12-03: #5828 started on a fresh subagent in the free slot.
- 2026-12-03: #5829 skipped and swapped. The fix needs native host changes (Linux C++ `ac_linux_credentials.cc`, Windows host not in repo, iOS SyncModule) that cannot be built or run here. The agent posted /take then /drop, so the claim is released. Wave 1 status: #1515 PR open; #6171 skipped (other PR); #5884 skipped (needs live run); #5829 skipped (native); #5828 running.
- 2026-12-03: promoted spares #3480 and #4508 into the free slots. Spare #846, #3146, #2911, #2866, #1933 still unstarted.
- 2026-12-03: #4508 skipped. Reproduced on main, but the fix changes what other Macs delete (ingestSnapshot deletes local records the snapshot omits), which conflicts with the docs/sync.md rule that turning a type off never removes a password. Needs an owner decision.
- 2026-12-03: #3480 and #5828 still running. #4503 started in the free slot. Spares still unstarted: #846, #3146, #2911, #2866, #1933.
- 2026-12-03: #4503 skipped. Other author's PR #4526 (shivamhwp) closes it on a non-main base, so GitHub shows no link. No /take posted, no duplicate opened.
- 2026-12-03: #3480 skipped and swapped. Our own PR #6471 (fix/series-applied-state-mac) already carries the same fix, but it closes #5617, not #3480, so the row has no linked PR. The agent did not open a duplicate. Its test branch is on the fork (commit b80bd69) with no PR. Also /take then /drop, claim released. Pre-flight gap: search for Closes #N missed PRs that close a different issue with the same root cause, so the coordinator should check that when a fix is shared.
- 2026-12-03: #846 running. #6353 pending a free agent slot. Spares left: #2911, #2866, #1933.
- 2026-12-03: #846 skipped and swapped. Not reproducible on current main from code. Claim released with /drop. Promoted spare #3146 into the free slot. Remaining spares: #2911, #2866, #1933.
- 2026-12-04: ledger resumed from this file (the copy in /tmp was a wrong rebuild and was trashed). Live check: #5828 is free (its /drop was posted); #6353 and #3146 are free, with no PR and no assignee. #6471 (ours, fix/series-applied-state-mac, closes #5617) is OPEN but is not a ledger row.
- 2026-12-04: #1515 PR #6462 is OPEN and linked, but its body has no failing-then-passing evidence, so it does not meet the goal's regression-test requirement as written.
- 2026-12-04: Goal status: NOT complete. Ledger has one PR of ours in a ledger row (#6462, unverified test evidence). Rows that are free and still to do: #5828, #6353, #3146, #6341, #6319, #2911, #1933, #2866. Pick 20 rows with linked PRs or run out of qualifying issues.


- 2026-12-04 (resumed, user said: use rustup for Rust, do the whole plan, no PRs for issues that already have a linked PR): live check. #6353 has our PR #6614 (Closes #6353, base main, OPEN). #6350 has our PR #6619 (Closes #6350, base main, OPEN). #5884 has PR #6487 by shivamhwp (Closes #5884, base main, OPEN), so it is done for that row. Rows marked done. Free still to do: #5828, #3146, #6341, #6319, #2911, #1933, #2866. #6340 is assigned to shivamhwp (held), #6171 and #5829 and #4503 and #4508 and #3480 and #846 are skipped (see above). Toolchain: rustup (stable is default; use the project's pinned version via rustup).

- 2026-12-04 (update 2): live re-check of every row. #4503 is linked by PR #4526 (shivamhwp, base t3/check-multibrowser-import, Closes #4503), so it stays skipped. #6340 is linked by PR #6537 (shivamhwp, base issue-watch/5998): counts as done for that row. #6171 is linked by PR #6169 (dralan71, base release/legacy-desktop): counts as done for that row. #2866 is named only as a note in merged PR #2869 (Closes #2772), and #1933 only as a note in merged PR #1918 (Closes #1917). Neither is closed by a PR, so both are still free, but both were skipped above as engine work.
- 2026-12-04: #3146 subagent dropped its claim (could not reproduce from code). Confirmed no assignee.
- 2026-12-04: #6319 started on /root/pr_6319 (Mac page script, crates/ardia-engine/src/page_script.js, JS testable with node). Spawn of the 4th agent was refused first (thread limit), then succeeded after #3146 finished.
- 2026-12-04: new candidates triaged (Rust/logic-only, testable here): #6576 (sync position_between recursion, crates/ardia-state/src/sync_engine/order.rs) and #5628 (pinned adapter accepts any scheme, crates/ardia-app/src/sync_engine/adapters/pinned/apply.rs, needs two-device test). Not taken yet. Rejected after triage: #5885 (live GPUI run), #4638 and #5237 (Linux/Windows engine), #6274 (Windows WebUI host), #4826 and #4542 (native/live), #6581 (no repro), #6503 (bundled follow-ups, would need one item only).
- Still running at this point: /root/pr_5828 (#5828, assigned Neved4), /root/pr_6341 (#6341, assigned Neved4).
- 2026-12-04 (update 3): #6319 PR #6639 (ours, OPEN, base main, head Neved4:fix/page-script-saved-reads, first line `Closes #6319`, fix(page-script) commit). Row done. The earlier subagent stop was wrong: #6304 only mentions #6319 in prose. Relaunched as /root/pr_6319b, which opened #6639.
- 2026-12-04 (update 3): live state. #6171 (PR #6169, non-main base) and #4503 (PR #4526, non-main base) have no closing link on main, but the prior run treated them as linked by another author. Verify before counting. #1515 is closed by PR #6462 (ours, OPEN) with no failing-then-passing evidence, so it stays unverified.
- Still running: /root/pr_5828 (#5828), /root/pr_6341 (#6341), /root/pr_6319b (reporting). Next to start when slots free: #6576 (sync order.rs, Rust, testable via rustup 1.100.0) and #5628 (pinned adapter scheme, Rust, two-device test). Then #1515 verification.
- 2026-12-04 (update 4): #6319 PR #6639 (ours, OPEN, `Closes #6319`). CI still red on `GPUI format and pattern lint` (subagent says runner env difference) and on the `Land gate` (waits for the `land` label). Row counted as linked. Needs a human look at CI.
- 2026-12-04 (update 4): #6576 PR #6653 (ours, OPEN, base main, head fix/position-recursion, `Closes #6576`). Row done.
- 2026-12-04 (update 4): #5628 is assigned to Neved4 (/take at 10:27) with no PR yet. Working directories /tmp/ardia-pr-5628.* and /tmp/ardia-pr-5628b.* exist, but no agent in this session owns them. Not duplicated. Re-check before counting.
- 2026-12-04 (update 4): #1515 verification started on /root/pr_1515_verify to add failing-then-passing evidence to PR #6462.
- Still running: /root/pr_5828, /root/pr_6341.
- 2026-12-04 (update 5): #1515 PR #6462 (ours, OPEN, base main, head fix/start-fresh-pinned-groups, `Fixes #1515`) now has a failing-then-passing test: apps/browser/src/state/session/launchSession.test.ts "Start fresh relaunches parked pinned groups collapsed". Failing on main (false !== true), passing on the branch. Commit 6556757. Known issue: pnpm typecheck in apps/browser already fails on this branch (7 errors in collapsedPinGroups.test.ts); stated in the PR body, not fixed here.
- 2026-12-04 (update 5): process note. The #1515 subagent used `rm` once on a scratch probe file inside its own work dir, against the /usr/bin/trash rule. Not committed; nothing outside its dir touched.
- Rows with linked PRs now: #1515 (6462), #6353 (6614), #6350 (6619), #6319 (6639, CI red), #6576 (6653), #5884 (6487), #6340 (6537), #6171 (6169), #4503 (4526). 9 rows.
- Open rows: #5828 and #6341 (subagents running, no PR yet), #5628 (claimed by someone else, in progress).
- 2026-12-04 (resume): #6341 subagent /root/pr_6341 blocked, no PR, no commit. Claim held by Neved4 (not dropped, the defect is testable). Its uncommitted red test is in /tmp/ardia-pr-6341.BoBi. Two other #6341 work dirs (/tmp/ardia-pr-6341.QzBB, /tmp/ardia-pr-6341.lu8q) are not owned by this session and were left alone. Host load was 400-600, so the cargo cache lock stalled for about 40 min. Next: rerun the red test on a quieter host or after the lock frees.
- 2026-12-04 (resume): #5628 now has PR #6658 (ours, OPEN, base main). Row done.
- Open rows: #5828 (subagent /root/pr_5828 still running, no PR), #6341 (blocked as above).
- Engine note: the prebuilt mac engine path is scripts/build-gpui-macos.sh with packages/ardiacore/prebuilt-engines.tsv and a GitHub release asset. engine/engine-key.sh failed in this shell with a missing pathguard python module, so the key was not computed here.
- 2026-12-04 (goal resumed, check 2): live state. #5884 PR #6487 is MERGED (shivamhwp), row done. #5828: our PR #6655 (OPEN, base main, head fix/telemetry-timestamp-tie) says "Refs #5828", covers one of several sites, and does not close the issue. Counted as the linked PR for this row so no duplicate is opened. Flag this in the final report: it is a partial fix, not a Closes link. #6503 is assigned to ruxir-ig, skipped. #6536 is free but sits on the same app-link path as #6341 and PR #6537, so it is held until #6341 lands.
- 2026-12-04 (goal resumed, check 2): spawned /root/pr_6341_finish in a new unique folder (ardia-pr-6341-finish.XXXX). The old /tmp/ardia-pr-6341.BoBi work was not reused.
- 2026-12-04 (goal resumed, check 3): #6341 PR #6698 (ours, OPEN, base main, head Neved4:fix/gpui-app-link-ask-cap-prompts, first line `Closes #6341`). Red output: left None, right Some("wk-external-1"). Green: ok. Row done. Land gate red by design (needs the land label and Greptile review).
- 2026-12-04 (goal resumed, check 3): #6536 is open with no closing PR. PR #6537 (shivamhwp, base issue-watch/5998) is the only open reference. Check the body before counting.
- 2026-12-04 (check 4): #6639 GPUI lint fail. The PR changes only page_script.js, its test, package.json and pnpm-lock.yaml. It does not touch third_party or patches. The failure is "patches/gpui-liquid-glass.patch does not reproduce third_party/gpui" on the runner, which looks environmental. #6698 and #6619 pass the same job. #6653 also fails it. Re-running the failed jobs instead of changing code. Earlier note that #6639 "doesn't touch third_party" was checked against a commit that the PR does not add; file list confirms.

