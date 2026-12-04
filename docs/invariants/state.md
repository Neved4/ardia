# Invariants: ardia-state

Scope: crates/ardia-state. Verification uses proptest (not a proof), exhaustive unit assertions, and one z3 encoding. No Kani, Verus or Lean.

| Invariant | Location | Status | Evidence |
| --- | --- | --- | --- |
| check_in_due fires exactly when elapsed time reaches CHECK_IN_AFTER_MS | src/ntp_extras.rs:423 | proptest (4096 cases over all i64, not a proof) | tests/invariants_check_in.rs `due_iff_the_exact_elapsed_time_reaches_the_threshold`, `check_in_fires_exactly_at_the_week_mark` |
| A finished check-in is never due | src/ntp_extras.rs:423 | proptest (4096 cases) | tests/invariants_check_in.rs `a_finished_check_in_is_never_due` |
| Once due, a check-in stays due as time moves forward | src/ntp_extras.rs:423 | proptest (4096 cases) and smt-unsat | tests/invariants_check_in.rs `once_due_it_stays_due_as_time_moves_on`; tests/invariants/check_in_due.smt2 (z3: unsat) |
| Loaded frames satisfy is_valid | Frame deserialization vs Frame::is_valid | counterexample | tests/invariants_frame.rs `loaded_frames_are_valid` (#[ignore]); repro: `cargo test -p ardia-state --test invariants_frame -- --ignored` fails with `[0.0, 0.0, -5.0, 10.0]` |
| calculate and evaluate never panic on arbitrary input | src/omnibox/calc.rs | proptest (4000 cases) | tests/invariants_calc.rs |
| evaluate returns only finite numbers | src/omnibox/calc.rs | proptest (256 default cases, not a proof) | tests/invariants_calc.rs `evaluate_only_returns_finite_numbers` |
| Nesting walks terminate and stay in bounds for every parent map of four groups | src/ (group nesting) | proved-exhaustive (all 4-group parent maps) | tests/invariants_group_nesting.rs |
| Row validator accepts only rows that parse as a group, for single and paired field changes | src/ (row validators) | bounded check (fixed candidate set, not exhaustive) | tests/invariants_row_validators.rs |
