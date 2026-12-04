# Invariants: ardia-app-host and ardia-app

Verification: unit and integration tests on macOS (the only host where the hosted start refuses). No Kani, Verus or Lean. The `ardia-app` edits are proptest-free unit tests for control protocol and IPC wire framing.

| Invariant | Location | Status | Evidence |
| --- | --- | --- | --- |
| Stopping before any start is a no-op; the first start is refused, the second returns START_AGAIN, and a failure-text pointer handed out earlier stays valid | crates/ardia-app-host/tests/start_once.rs | verified (macOS integration test) | `the_start_runs_once_and_a_text_handed_out_earlier_stays_valid` |
| A second start keeps the first refusal text | crates/ardia-app-host/tests/refusal_text.rs | counterexample (ignored) | `a_second_start_keeps_the_first_refusal_text`; repro: `cargo test -p ardia-app-host --test refusal_text -- --ignored`. Fails: text becomes "the app was already started in this process". |
| Control protocol and IPC wire tests in ardia-app | crates/ardia-app/src/control_protocol.rs, src/ipc_wire.rs | verified (unit tests added, see commits) | tests appended in the existing `mod tests` blocks |

Not in this doc: the host-loop ordering and ownership rows from the original plan are not covered. Those edits lived in `host_loop.rs` and `registry.rs`, which are production code, so they were set aside and not committed.
