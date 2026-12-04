# Shared brief: property tests for fixed bugs in ardia

Repo: github.com/ardia-browser/ardia. Fork: Neved4/ardia. Work branch: test/property-tests (on the fork only).
Shared workspace: /Users/darwin/tmp/ardia-proptests.U8Nymx. Inventory: inventory.md (rows: PR or commit, status).
Do not edit inventory.md. Write your results to results/<your-task-name>.md (one row per fix: ref, area, invariant, status, pre-fix result).

## Hard rules
- No production code changes. Only add test files or test-only code (#[cfg(test)], tests/, dev-dependencies already in the lockfile). If a property test exposes a live bug: keep it as #[ignore = "live bug: <ref>"] with a comment-free reason, and report it.
- Toolchains via asdf: Rust 1.100.0 (rust-toolchain.toml), Node 24 (.nvmrc). Never install rustup via Homebrew.
- Every cargo run: plain `cargo` in your own worktree with your own CARGO_TARGET_DIR (repo rule: never share a target dir across trees). scripts/agent/run refuses old copies, so use it only in a worktree at the current upstream main.
- Property tests: proptest for Rust (already a dev-dependency in ardia-state, ardia-app, ardia-theme, ardia-ui: check Cargo.toml before adding anything), fast-check for TS only if it is already a dependency of that package.
- Per fix: (1) read `git show <commit>` and its tests; (2) state the invariant the fix restores, not the exact input; (3) write a proptest over that invariant; (4) keep one pinned example of the original failing input; (5) prove it fails on the pre-fix parent (`<commit>^`) and passes on the branch head. A test that passes on the old code does not count. A test that fails only because a symbol does not exist on the old code does not count either: mark it skipped with that reason.
- Skip fixes that are not property-testable (UI pixels, visuals, build, config, CI) and say why.
- Commit: one fix per commit, atomic, title `test(<scope>): <imperative summary>` with non-empty scope. Commit body: the invariant and the pre-fix result. No Co-Authored-By or "Generated with" lines.
- Push discipline: `git fetch fork test/property-tests`, rebase onto it, run your area's tests, then `git push fork HEAD:refs/heads/test/property-tests`. Never force-push. If the push is rejected, fetch, rebase, retest, push again.
- Keep fork main equal to upstream main. Do not open PRs.
- Use asdf toolchains; do not run the full workspace suite yourself (the coordinator does that at the end).

## Setup for each agent
  cd /Users/darwin/tmp/ardia-proptests.U8Nymx/wt-main
  git fetch fork test/property-tests && git worktree add -b work/<task> /Users/darwin/tmp/ardia-proptests.U8Nymx/w-<task> FETCH_HEAD
  cd /Users/darwin/tmp/ardia-proptests.U8Nymx/w-<task>
  Work there. Pre-fix check: git worktree add --detach /Users/darwin/tmp/ardia-proptests.U8Nymx/p-<task> <commit>^ and run the same test file there with CARGO_TARGET_DIR set to a separate dir.

## Completion standard (decided by the owner, applies to every row)
Every inventory row ends in exactly one of three states, and each state needs evidence:
1. covered: a committed test that fails on <commit>^ (a real assertion failure, not a missing symbol or compile error) and passes on the branch head. Log the pre-fix and head results in the commit body.
2. already covered: an existing test in the repo that fails on <commit>^ and passes on head. Name the file.
3. skipped: the invariant can't be discriminated by a test. The reason must come from a probe, not only from the diff. Probe = run the best available test on <commit>^ and on head. Accepted skip reasons: no runnable surface at head (file deleted), the fix adds the only symbol the invariant needs (no parent-side expression), the parent already passes (not a fix-specific invariant), or the change is native/visual with no node or cargo surface. A skip based on file type or diff shape alone is not valid.
Rows in results/*.md that were skipped on diff shape alone must be re-probed before they count.
The branch is test/property-tests, rebased on origin/main as of 7279ff69c. Rebase again only if main moves; use --force-with-lease pinned to the head you reviewed.
