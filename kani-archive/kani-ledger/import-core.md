# Kani ledger: ardia-import-core

Worktree: /Users/darwin/tmp/ardia-proofs-import (branch test/kani-proofs-import-core, base upstream/main 95dceb4312)
Toolchain: Kani 0.68.0, CBMC 6.11.0, nightly-2026-08-21 (rustup default untouched)

## Harnesses

Zero harnesses passing with a negative control. Nothing is committed for Kani.

| harness | bound | property | result | time | negative control |
|---|---|---|---|---|---|
| netscape_tokenizer_terminates_and_never_panics_on_4_bytes_of_tag_alphabet | 4 bytes over {<,>,D,T,/} | Err(Unreadable), terminates, no panic | TIMEOUT (300 s), also with #[kani::unwind(6)] | 300 s x2 | not run |
| scanner_yields_at_most_len_tags_on_4_bytes | 4 bytes over {<,a,/,>} | scanner exhausted after 4 calls | not run to completion (superseded by the wrap-up stop) | - | not run |
| entity_decoding_never_grows_text_on_6_bytes | 6 bytes | output length <= input | not run | - | not run |
| netscape_size_gate_is_exact_on_0_to_8_bytes | len, limit <= 8 | TooLarge / Unreadable exact | not run | - | not run |
| chromium_account_file_is_never_silently_dropped_on_0_to_8_bytes | len, limit <= 8 | account file is an error | not run | - | not run |
| chromium_account_file_of_3_structural_bytes_is_always_an_error | 3 bytes over {{,},x} | Err(Unreadable) | not run | - | not run |

The harness source was removed from the worktree before commit and is not part of the branch. Backup copy (outside the repo): /Users/darwin/tmp/kani-backups/import-core/kani_proofs.rs.

## Production fix (committed, not a Kani proof)

- Commit d09f3478f1 `fix(import-core): report a malformed account bookmarks file as an error`
- chromium_bookmarks_with: malformed or oversized AccountBookmarks now returns Unreadable or TooLarge. A missing file is still skipped.
- Regression tests: a_malformed_account_file_is_an_error, a_missing_account_file_is_still_skipped.
- Test expectations changed for three shared-vector cases and the oversized-account assertion. The shared file packages/core-rs/tests/import-bookmarks-vectors.json (also read by Swift and Linux readers, ABI.md, dia-parity.md) still records the old skip. Not changed here; needs an owner-approved update.

## Gates (run on committed HEAD d09f3478f1, worktree clean)

- cargo fmt --all -- --check: exit 0
- cargo clippy -p ardia-import-core --all-targets -- -D warnings: exit 0
- cargo test -p ardia-import-core: exit 0 (10 + 12 + 1 + 11 passed, 0 failed)

## Findings

- Issue #6468-style claim check: the chromium malformed-account defect is confirmed and fixed (above).
- Brief said json::nesting_within already has a proof on this base: no #[cfg(kani)] code exists in this worktree.
- Brief said netscape tokenizer under 4 symbolic bytes is viable: it timed out at 300 s, the UTF-8 validation loop in the from_utf8 path did not converge. Not a passing proof.
