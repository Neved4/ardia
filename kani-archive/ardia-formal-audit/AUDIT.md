# Ardia security property audit and formal verification pilot

Status: audit delivered. Pilot blocked. No PR opened. Nothing pushed.

Worktree: /Users/darwin/tmp/ardia-formal-verification-pilot
Branch: test/formal-verification-pilot, based on upstream/main 656cea16cb (no commits added, clean tree)
Preserved and untouched: ardia-kani-8Qd39A/wt-update, wt-import, wt-sync (their edits and the untracked third_party file), and the scripts/dmg/DS_Store deletion in the main repo.

## Blocking reason

The one candidate that passed the selection test (Rust, narrow boundary, security relevant, production code) is the JSON nesting gate in `ardia-import-core/src/json.rs`. A Kani harness that calls production `json::parse` on a symbolic byte string timed out at 300 s in both attempts:

- 8 symbolic bytes, `unwind(12)`, alphabet of 9 structural bytes: exit 124 at 320 s (log /tmp/kani1.log, CBMC was still unwinding `serde_json` after about 3,000 lines of output).
- 5 symbolic bytes, `unwind(10)`: exit 124 at 300 s (log /tmp/kani2.log).

The 300 s limit was not raised. No harness passed, so there is no negative control result and no timing for a passing proof. I deleted the harness draft and reverted `lib.rs`.

The earlier Kani evidence that symbolic `serde_json` parsing is intractable is confirmed by these runs.

## Found defect (reproduced, not a proof)

Malformed account-only bookmark data returns success.

- Code: `packages/core-rs/crates/ardia-import-core/src/chromium_bookmarks.rs`, `chromium_bookmarks_with`. The account branch is `account.and_then(Result::ok).and_then(|bytes| roots(bytes, ...))`. When `roots` returns `None`, the account data is dropped silently and the function returns `Ok`. The local branch maps the same failure to `Err(ImportError::Unreadable)`.
- Probe (temporary test, deleted afterward):
  - `chromium_bookmarks(Missing, Bytes(b"{not json"))` returned `Ok(BookmarkNode { title: "Bookmarks", children: Some([]) ... })`.
  - `chromium_bookmarks(Bytes(b"{not json"), Missing)` returned `Err(Unreadable)`.
- This matches the owner's finding and the contract that malformed input returns an `ImportError`. Fixing it changes production behavior, so per the owner's constraints it needs approval before implementation.

## Audit table

Rank key: 1 is highest. "Traced" means the code was read in this run. "Located" means a keyword search found the files, and the property was not checked against the code. Verifier fit: "Rust" means Kani or Verus can call the Rust function directly. "No" means Chromium C++, Objective-C++, or the Swift/Kotlin side, which Kani and Verus cannot prove against production code.

| Rank | Area | Code location | Property | Trust boundary | Attacker-controlled input | Existing tests | Proof method | Verifier fit | Assumptions | Limitations | Status |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | Import: Chromium account file | `packages/core-rs/crates/ardia-import-core/src/chromium_bookmarks.rs` (`chromium_bookmarks_with`) | Malformed account data returns `ImportError`, never `Ok` | Profile file on disk to parsed tree | Bookmark JSON bytes in the account profile | `tests/chromium_bookmarks.rs` (10 tests, shared vectors) | Kani on the pure function (after fix) | Rust | Fix changes behavior from `Ok` to `Err`, which needs owner approval | The fixed function still depends on `serde_json` parsing, so the symbolic case needs a bounded or concrete-structure strategy | Defect reproduced. Pilot blocked on approval. |
| 2 | Import: JSON nesting gate | `ardia-import-core/src/json.rs` (`parse`, `nesting_within`) | `parse` never returns a value whose container depth exceeds `max_depth` | Profile file to recursion in `serde_json` (recursion limit disabled) | Bookmark JSON bytes | 4 unit tests in `json.rs` (example depths) | Kani, symbolic bytes | Rust, but blocked | Bounded input length and structural alphabet | Symbolic `serde_json` times out at 300 s (8 and 5 bytes). Would need a concrete or grammar-based input generator. | Pilot attempted, timed out. |
| 3 | Import: Netscape HTML | `ardia-import-core/src/html.rs`, `netscape_bookmarks.rs` | Tokenizer terminates on every bounded input, and malformed input returns `Err` | HTML bookmark file to tree | HTML bookmark bytes | 6 tests in `html.rs`, 11 in `tests/netscape_bookmarks.rs`, 1 attribute memory test | Kani, bounded length | Rust | Input length bound | Not run in this audit | Located, not run. |
| 4 | Update: version ordering and size | `packages/core-rs/crates/ardia-update-core/src/version.rs` (`MAX_VERSION_BYTES = 64`) | Oversized or malformed version rejected, stable channel cannot downgrade | Update manifest to install decision | Manifest version string | Crate tests (not counted in this run) | Kani on `Version::parse` with small bound | Rust | Byte length bound | Earlier evidence: symbolic `Version::parse` timed out. Derived `Ord` tests were tautological and are not proofs. | Located, not run. Earlier harness rejected. |
| 5 | Update: manifest parsing and signature | `ardia-update-core`, `ardia-update-verify` | Malformed or oversized manifest rejected before install | Network to verification to install | Manifest bytes | `scripts/linux/update-helper-test.sh`, crate tests | Kani on parser (bounded) | Rust for parser, No for crypto path | Cryptographic correctness assumed | Signature verification is a separate audit | Located, not run. |
| 6 | Sync: record validation, HLC, scope, vault IDs | `packages/core-rs/crates/ardia-sync-core/`, `crates/ardia-app/src/sync_engine/` | Cross-scope application rejected, monotonic version state, malformed IDs rejected | Synced record to local state | Remote sync records | `ardia-sync-vectors`, `sync_engine/*/tests.rs`, `growth_invariants.rs` | Kani on bounded record decode | Rust | Bounded record size | Earlier evidence: HashSet/BTreeSet vault list and `getentropy` timed out | Located, not run. |
| 7 | Shell migration | `packages/core-rs/crates/ardia-shell-migration/` | Hostile shell input rejected without partial migration | Shell config file to migration | Hostile config files | 48 + 35 + 27 + 12 tests, `tests/hostile.rs` | Kani or audited follow-up | Rust | Not traced | Not traced | Located, not run. |
| 8 | Navigation and URL handling | `crates/ardia-state/src/omnibox/url.rs` | Unsafe schemes rejected in search paths | Omnibox text to navigation request | Typed or pasted text | `packages/core` TypeScript tests (per `CONTRIBUTING.md`) | Kani on Rust parser (bounded) | Rust for parser, No for Chromium navigation policy | Parser proof does not prove Chromium's navigation policy | Not traced | Located, not run. |
| 9 | Permissions and private browsing | Chromium C++ (`engine/chromium`), Rust state in `crates/ardia-engine` | One origin's grant cannot authorize another, private contexts cannot use regular-profile state | Page origin to permission decision | Page origin, prompt response | Engine checks, not Rust | Audited follow-up | No | Chromium code is not in this tree as Rust | Kani and Verus cannot verify C++ | Follow-up only. |
| 10 | Extensions (install approval, incognito, storage) | Chromium C++ (`engine/chromium`), `crates/ardia-app/src/app_commands.rs` (located) | Unapproved synced extension not installed, incognito within policy | Sync or store to install decision | Extension manifest, sync record | Not traced | Audited follow-up | No (engine side) | Not traced | Not traced | Follow-up only. |
| 11 | Page messaging and engine bridge | `crates/ardia-engine/src/lib.rs` (held messages, located), `engine/` | Queued message bound to correct page or document, malformed calls rejected at the boundary | Page channel to host API to engine | Page JS message payload | `crates/ardia-engine/src/mock.rs` | Kani on Rust decoder (bounded), audited follow-up for C++ bridge | Rust for decoder, No for bridge | Not traced | Not traced | Located, not run. |
| 12 | Downloads and file paths | `crates/ardia-app/src/control_ops/downloads.rs`, `files.rs`, `download_hooks.rs` (located) | Destination path stays inside allowed directory, failed download leaves no partial state | Page download to file system | Download filename and URL | Not traced | Kani on Rust path validator (bounded) | Rust if validator is pure | Not traced | Not traced | Located, not run. |
| 13 | Passwords and autofill | `crates/ardia-app/src/control_ops/` (located), Chromium native path | Credentials read or written only for the matching origin | Native credential store to page | Page origin | `crates/ardia-sync-vectors/tests/password_reads.rs` | Audited follow-up for native path | Partly (origin check in Rust), No for native store | Not traced | Passwords stay on the native path by design (`CONTRIBUTING.md`) | Located, not run. |
| 14 | Storage and site-data isolation | Chromium C++ (`engine/chromium`) | One origin cannot read another origin's storage | Renderer to storage | Page origin | Engine tests | Audited follow-up | No | Not traced | Not traced | Follow-up only. |
| 15 | Tab lifecycle and restore | `crates/ardia-app/src/adopt.rs`, `busy_tabs.rs` (located) | Stale state from a previous document refused, restore only records for the intended profile | Engine state to app state | Restored session records | Not traced | Kani on pure restore filter | Rust | Not traced | Not traced | Located, not run. |

## Checks actually run

All commands ran from `packages/core-rs` in the worktree with the PATH from the owner's constraints. Results are for this worktree at 656cea16cb.

| Check | Command | Result | Time |
|---|---|---|---|
| Format | `cargo fmt --all -- --check` | Pass (exit 0) | 0.9 s |
| Clippy | `cargo clippy -p ardia-import-core --all-targets -- -D warnings` | Pass | 49 s |
| Tests | `cargo test -p ardia-import-core` | Pass: 10 (lib), 10 (chromium_bookmarks), 1 (netscape_attribute_memory), 11 (netscape_bookmarks), 0 doc. 32 passed, 0 failed | about 3 min 45 s wall |
| Kani pilot draft, 8 bytes, unwind 12 | `cargo kani -p ardia-import-core --harness accepted_json_never_exceeds_the_depth_cap` | Timeout (exit 124) | 320 s limit hit |
| Kani pilot draft, 5 bytes, unwind 10 | same harness | Timeout (exit 124) | 300 s limit hit |
| Negative control | not run (no passing proof) | Not run | n/a |
| Defect probe | temporary integration test (deleted) | Account-only malformed returned `Ok(empty)`, local-only malformed returned `Err(Unreadable)` | under 1 s |

Not run: the CI clippy form `--locked --all-targets --all-features`, the full `packages/core-rs` test suite, the other crates, the `tests/boringssl` crate, Verus (not installed), and every Kani harness in the table except the two timeouts above.

Note on the CI form: the workflow `.github/workflows/rust.yml` runs `cargo clippy --locked --all-targets --all-features -- -D warnings`. The run above omitted `--locked` and `--all-features`, so it is a narrower check.

## Upstream guidance that constrains any PR

From `CONTRIBUTING.md` on upstream/main:

- Outside the vouched list, a PR is accepted only for a bug fix, and the issue it closes must carry the `bug` label. Feature or refactor PRs get `not-a-bug-fix`.
- Every PR closes an issue (`Closes #<issue>`). Take the issue first with `/take`.
- One problem per PR.
- Tests must run real production code. "A copy of the logic inside a test proves nothing."
- No code comments.
- Commit messages carry the why.

The owner's goal asks for a Kani pilot PR, but issue #6468 (open, assigned to Neved4, no labels) covers a proof task and says it should "touch no production behavior." Under `CONTRIBUTING.md`, a proof-only PR from an outside contributor would not carry a `bug` label, so it would get `not-a-bug-fix`. The owner should decide whether the team account can open it.

## Recommendation

1. Owner decision: approve the production change for the account-file defect (`Err(Unreadable)` for malformed account-only data), which is a real bug and a bug-fix PR. It needs a `bug` labelled issue before a PR.
2. For the proof: use a bounded input strategy that does not symbolically explore `serde_json`. Either (a) prove the nesting gate over a fixed set of structural shapes generated from a grammar, with `serde_json`'s real `Value` depth as the oracle, or (b) replace symbolic parsing with concrete-shape enumeration. Both need a new timing run within 300 s before anything is claimed.
3. Do not rely on the earlier tautological harnesses or the symbolic `Version::parse`, manifest, HashSet, `getentropy` and HTML/JSON harnesses.

## Proposed PR title and body (for approval, not opened)

Title: `fix(import): reject malformed Chromium account bookmarks`

Note: this follows upstream `CONTRIBUTING.md` (bug fix, `bug` label, `Closes #`). The `<type>(<scope>)` form in `dev/git.md` applies to commit titles. The PR title rule for upstream repos is the repo's own guidance, so this title is a draft.

Body:

```
Closes #<issue, to be created with the bug label>

### What
Malformed account-only Chromium bookmark data now returns `ImportError::Unreadable`, matching the local-file path, instead of `Ok` with an empty tree.

### Why
`chromium_bookmarks_with` drops a failed account parse without an error. A malformed `AccountBookmarks` file with no local `Bookmarks` file returns success with no bookmarks, so the import reports nothing and no error.

### Reproduce
1. Create a profile folder with only `AccountBookmarks` containing `{not json`.
2. Call `chromium_bookmarks(ProfileFile::Missing, ProfileFile::Bytes(b"{not json"))`.
3. Observed on upstream/main 656cea16cb: `Ok` with an empty `Bookmarks` folder.
4. Expected: `Err(ImportError::Unreadable)`.

### How it was tested
- `cargo fmt --all -- --check`: pass
- `cargo clippy -p ardia-import-core --all-targets -- -D warnings`: pass
- `cargo test -p ardia-import-core`: 32 passed
- Probe in step 2: before the fix, `Ok`. After the fix: [to be run, not yet done]
```

Placeholders above must be filled only after the fix and the new test run. No formal proof is claimed in this PR.

## Evidence

- Harness draft and logs: /tmp/kani1.log (8 bytes, timeout), /tmp/kani2.log (5 bytes, timeout)
- Format and test outputs: this run's terminal output, summarized above
- Worktree state: `git status --short` empty at 656cea16cb
