# packages/* + engine/ + patches/ + scripts/ + tools/ + tests/ + docs/: results (worker /root/packages_engine_rest)

Status: IN PROGRESS. Batch 2 of the pure-logic candidates is done. Non-logic commits are still pending and must be confirmed per commit from their diffs.
Branch: test/property-tests on Neved4/ardia (fork). Work worktree: w-packages_engine_rest (branch work/packages_engine_rest).
Pre-fix worktree: p-packages_engine_rest (detached; moved to each fix's <commit>^ before its check).
Toolchain: Node 24.23.0 (asdf). Rust not yet touched.

## Scope and method
- Source: `git log origin/main -i -E --grep='fix|bug|regress' -- packages engine patches scripts tools tests docs`.
- Merge commits matching the grep: 197 (all skipped, reason "merge commit").
- Non-merge commits: 1318. Classified by changed-file type (heuristic, not reviewed commit by commit).
- Test style: seeded loops in node:test (no fast-check dependency in packages/core). Rust packages have no proptest dependency; not yet started.
- Verification: test file run on head (w-packages_engine_rest) and on <commit>^ (p-packages_engine_rest). Only a failing-on-parent test counts.

## Covered (test pushed, fails on parent, passes on head)
| Ref | Area | Invariant | Test file | Pre-fix result |
|---|---|---|---|---|
| 0d81128f9 | core bangs | a '?' prefix is never a bang; a template with the terms in its host never matches; a match keeps its template's origin | packages/core/src/bangs.property.test.ts (ea3bab6f9 → eeda2126a) | fails: "?!gh react !w" matches Wikipedia with query "?!gh react"; "!rtfd evil.example/" matches rtfd |
| 01100e5b5 | core omnibox | fixupUrl and classifyPaste never produce a javascript: or view-source:javascript: URL | packages/core/src/omnibox.property.test.ts (947a17771) | fails: fixupUrl("javascript://x%0Aalert(1)") returns the javascript URL; classifyPaste returns "go" to it |
| 71f02afe4 | core suggest (settings) | a typed chrome://settings address suggests chrome://settings with its tail kept | packages/core/src/settingsRouting.property.test.ts (de12e0001) | fails: "chrome://settings" suggests ardia://settings |
| b525a4d5d | core suggest (settings) | a typed ardia://settings address stays ardia://settings, never chrome:// | packages/core/src/settingsRouting.property.test.ts (468d6cfc6) | fails at 71f02afe4: "ardia://settings" suggests chrome://settings |
| 0411d8ff1 | core omnibox (host:port) | a host with a port is a URL (http for a single label, https for dotted), and digits:digits is never a URL | packages/core/src/hostForm.property.test.ts (f37150564) | fails at 0411d8ff1^: "myserver:8080" and "localhost:3000" return null; "café.de:780" returns null |

## Skipped with reason
| Ref | Reason |
|---|---|
| dca4bb3ae | Performance only (letter/digit mask prefilter in fuzzy.ts); output does not change, so no invariant fails on the parent. |
| 2c414456c | Test-only commit; the diff removes and renames test files and fixtures (apps/browser scripts). Not a product fix. |
| 267c89036 | Behaviour change is in apps/browser/src/store/tileFolders.ts and apps/browser/src/sync; packages/sync/src/scope.ts only drops a dead `stamp` callback. Outside my scope and no invariant in packages/*. |
| 7d0aa7189 | Refactor: a hand-kept TLD set is replaced by PSL_TLDS. The old KNOWN_TLDS is module-private (not exported), so no parent-side invariant can be observed without a snapshot of the list. Snapshot tests are not invariants. |
| 0cb7eebc6 ... 4a7d5884f (apps/browser UI) | Bangs UI and command bar in apps/browser (out of scope); the in-scope core rule is covered by ea3bab6f9. |
| 8a6c25b39, c6ebf08a8, b11efee9b, f03837e79, ac515045e, 0f8053d91 | Changed files are in apps/browser or apps/phone or packages/shell Swift; not in my scope. Confirmed from the stat, not the file type. |

## Pending (not decided yet)
Pure-logic candidates in packages/core, packages/sync, packages/import, packages/hostapi, packages/ardiacore/src, packages/core-rs (about 132 commits; the list is in the worker's notes). Examples still to check:
- 71f02afe4, b525a4d5d: typed settings URLs (chrome:// and ardia://settings). Existing example tests in suggest.test.ts. Possible property test.
- 0411d8ff1: typed host:port, IDN hosts, known TLD list (url.test.ts).
- 2abf33b37, b11efee9b: typed redirect watch, ASCII host (state logic, may need browser-side code).
- 267c89036, 428ff32ff, fd945bc7a, 57a7927f5, 4daf335ca: sync folder names and snapshot writes (packages/sync/src/scope.ts).
- 7624af095: sync apply-batch memory bounds (ardia-sync-core keys.rs, Rust).
- 3895f4f44, 6ddecb86e, ee80eb017: Windows migration resume rules (ardia-shell-migration chromium.rs, Rust).
- 7d0aa7189, 9e5b115bc, 0411d8ff1: omnibox known-TLD and crash-name logic.
- b27858363, 78ce3b003: engine replica cookie carry rules (ardiacore webkit.ts, generated sites.ts).
- Others in the 132-row list not yet read.

## Pending by category (heuristic, not reviewed)
- docs-only: 344 commits (skip with reason "docs only" once confirmed).
- tooling/CI/scripts/build only: about 150 commits (skip with reason "build/CI/config").
- Swift, Kotlin, CSS, assets, plist, UI-only (.tsx) and visual: roughly 400 commits (skip with reason "native or UI or visual; not property-testable here").
- Engine C/C++ and Linux/Windows/Android/iPhone code: about 900 commits overlap with these categories; they still need a per-commit decision.

The categories overlap, so the counts are not additive. Nothing above has been read commit by commit except the rows in the tables.
