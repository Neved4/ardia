# Plan: 20+ test-backed bug-fix PRs to ardia-browser/ardia

## Context
Goal: open exactly 20 PRs against `ardia-browser/ardia` (upstream, `main`) from the fork `Neved4/ardia`, but only for issues that have no linked PR and no assignee. Stop at 20, or at the number of such issues if fewer than 20 exist. (Check at start: `is:open no:assignee -linked:pr` returned 200+ results, the search limit, so 20 is reachable.) Each PR fixes one open, unclaimed issue, with a regression test added first. Ledger goes in `/tmp/issues-taken<int>.md`. One subagent per PR. Skip anything needing visual verification.

Facts established (read-only):
- `gh` is logged in as `Neved4` (ADMIN on the fork). `Neved4` is on `.github/VOUCHED.td`, so the 3-open-PR cap and bug-only rule do not apply, but prefer `bug` issues.
- CONTRIBUTING rules that bind every PR: issue first, `Closes #N` in body, comment `/take` on the issue before opening, one problem per PR, no code comments, reproduce with a failing test then show it passing under "Verification", no Dia/screenshot evidence needed for logic fixes, end the body with model and harness, don't bump versions or the appcast, no real browser profiles in tests, `ARDIA_DATA_DIR` throwaway for any app run.
- Local rules: scoped Conventional Commit titles (`fix(sync): ...`), branch `fix/<desc>` or `test/<desc>`, `git clone --depth=1`, no semicolons or em dashes in PR text, delete only via `/usr/bin/trash`, check `~/.agents/rules/github/ci.md` after opening. Rust via asdf (`rust 1.100.0` per `~/.tool-versions`), node/pnpm present.
- Free-issue query: `is:open no:assignee -linked:pr`. Issues with an assignee or linked PR are off limits.

## Candidate shortlist (non-visual, logic or test fixable)
Primary (~30 listed so failures can be swapped out):

| Area | Issues |
| --- | --- |
| Flaky/test fixes | 6457 legacy_install lock Busy, 6447 sync_init drain, 6344 launch-retry test, 6294/6254 Windows access-violation (only if reproducible from code), 3442/3878 Linux acceptance flakes (skip if CI-only) |
| Sync/data | 6451 backup past 4096 journal files, 5829 password delete after edit, 5828 timestamp ties, 5628 pinned tab address any scheme, 4638 Recreate Folder, 4508 snapshots include disabled types |
| Import | 4503 percent-encoded host grouping, 4502 and 4501 cancelled import writes, 6274 Windows Firefox profile detect |
| GPUI logic | 6341 and 6340 app-link ask cap/navigation, 6350 nested group drop, 6381 tab switcher stale picture (logic part), 5885 CLI `browse open` 0x0 viewport, 5884 `tabs.readActivePage`, 5484 lost engine events on full queue, 5237 Linux watcher miss, 6184 notification slot state machine |
| Scriptlets/page script | 6353 NBSP directive, 6319 page-replaceable values, 6321 phone image address policy |
| Tooling/CI | 5617 and 3480 `series.py apply`, 6291 CLA sign phrase, 3843 publish rerun, 6171 Peek loop on pinned group move (verify repro first) |

Deferred or skipped: UI/polish (6434, 6425, 5916, 6383), Android/iOS-only builds that can't run here, engine C++ (6163), features and discussions (6432, 6413, 6403).

## Process (coordinator)
1. Create `/tmp/issues-taken<int>.md` with columns: issue, title, status (planned / taken / PR URL / skipped+reason), branch, test added, subagent.
2. Pre-flight per issue: `gh issue view N --comments` to confirm still unassigned, no linked PR, fixable without visual checks. Drop and swap otherwise.
3. Launch subagents in waves of about 5. Each gets its own `mktemp -d /tmp/ardia-pr-<N>.XXXX` and a shared `CARGO_TARGET_DIR=/tmp/ardia-target-shared`.
4. Each subagent, in order:
   - `gh repo sync Neved4/ardia --branch main`, then `git clone --depth=1 https://github.com/Neved4/ardia` into its dir, add `upstream` if needed, branch `fix/<desc>` off fresh main. Re-sync before pushing and rebase if upstream moved.
   - Read root `CONTRIBUTING.md`, `AGENTS.md`, `docs/agent-brief.md`, `docs/testing.md`, the issue and its comments.
   - Re-check the issue is unclaimed, comment `/take`, confirm assignment (`gh issue view N --json assignees`). If someone else holds it, stop and report `skipped`.
   - Write a failing regression test against production code, run it and capture the failure. Fix with the smallest change, no comments, match surrounding idioms. Run it green plus neighbouring tests, plus `cargo fmt`/`clippy` or `pnpm typecheck` and `pnpm test` as relevant.
   - Atomic commit(s): `fix(<scope>): <imperative>` with a plain-paragraph why. Push to `Neved4/ardia`, open PR with `gh pr create --repo ardia-browser/ardia --base main --head Neved4:<branch>`.
   - PR body: `Closes #N` first line, `### What`, `### Why`, `### Reproduce`, `### Verification` (failing test output before, passing after), model and harness line. No semicolons or em dashes. Verify base/head and body issue link after creation.
   - Report back: PR URL, test name, before/after summary, anything skipped.
5. Coordinator updates `/tmp/issues-taken<int>.md` after each report, replaces failed or claimed issues from the shortlist until 20 PRs are open, then checks CI per `ci.md` and addresses review threads in follow-up passes.

## Stop condition
- Stop when every issue in `/tmp/issues-taken<int>.md` has a linked PR, whether ours or someone else's (check `gh issue view N --json closedByPullRequestsReferences` or the issue timeline). Ours counts if OPEN or MERGED. Another author's PR also counts as done for that row.
- Stop at 20 ledger rows at most, or when qualifying issues run out.
- If a row's issue gets a PR from someone else before we open ours, mark the row `skipped: linked by other PR` and do not open a duplicate.

## Verification
- `/tmp/issues-taken<int>.md` lists 20+ rows with PR URLs.
- Do NOT count by `gh pr list --author Neved4`: other agents also open PRs from this account, so that count is not a valid measure.
- The source of truth is the ledger `/tmp/issues-taken<int>.md`. Each of its 20 rows made by this campaign has a PR URL. For each row, `gh pr view <URL> --json baseRefName,headRefName,body,state` must show base `main`, head `Neved4:fix/<desc>` (or `test/<desc>`), body starting `Closes #N` with the same N as the row, and state OPEN or MERGED. Each row's issue must be assigned to Neved4 (`gh issue view N --json assignees`).
- Each PR contains a test that fails on `main` and passes on its branch (output quoted in the body).
- No PR touches versions, appcast, or adds code comments.

## Risks
- Volume: maintainers have scarce review time. 20 PRs at once may be slow-walked. Quality bar is high; weak tests get bounced.
- Some candidates may need a built Mac app or Linux/Windows CI to repro. Swap them, do not fake them.
- Concurrent cargo builds are heavy on disk and CPU, hence waves of about 5 and a shared target dir.
