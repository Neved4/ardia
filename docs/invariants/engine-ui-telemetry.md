# Invariants: ardia-engine, ardia-ui, ardia-telemetry

Status: partial. ardia-telemetry and the pending-reply part of ardia-engine are covered. The FFI boundary in ardia-engine (abi.rs, events.rs, bridge_event.rs) and all of ardia-ui are not yet mined.

Verification: proptest and unit tests (not proofs). Mutation checks are reported per row.

## ardia-telemetry

| Invariant | Location | Status | Evidence |
| --- | --- | --- | --- |
| Scrubbed text never exceeds its cap | crates/ardia-telemetry/src/sanitize.rs `scrub_text` | proptest (2000 cases) + mutation-checked (a broken cap makes the test fail) | tests/invariants_sanitize.rs `scrubbed_text_fits_the_cap` |
| Scrubbed text contains no control characters | src/sanitize.rs `scrub_text` | proptest (2000 cases) | `scrubbed_text_is_one_line_without_control_characters` |
| Cleaned properties keep only valid keys and scalar values | src/sanitize.rs `clean_properties` | proptest (2000 cases) | `cleaned_properties_keep_only_valid_keys_and_scalar_values` |
| Only loopback http endpoints are accepted for tests | src/lib.rs `test_endpoint` | proptest (2000 cases) + unit | `only_loopback_http_endpoints_are_accepted`, `an_endpoint_outside_the_isolated_loopback_is_refused` |
| A non-empty consent epoch round-trips; an empty one is no consent | src/consent.rs `Consent::from_epoch` | proptest + unit | `a_consent_epoch_round_trips`, `an_empty_consent_epoch_is_no_consent` |

## ardia-engine (pending replies)

| Invariant | Location | Status | Evidence |
| --- | --- | --- | --- |
| Raw completion status maps 0 to Ok, 2 to Cancelled, every other value to Error | crates/ardia-engine/src/reply.rs `CompletionStatus::from_raw` | proved-exhaustive over -1000..=1000 (not all i32) | tests/invariants_reply.rs `every_raw_status_maps_to_a_known_status_and_only_0_and_2_are_special` |
| A completion is delivered once; a second completion or cancel is refused | src/reply.rs `complete_with` | unit + proptest (500 cases). Mutation check inconclusive: the mutation that re-delivers was not observable, so this is not mutation-checked | `a_completion_is_delivered_once_and_a_second_is_refused`, `ids_are_unique_and_each_completes_exactly_once` |
| A withdrawn id is never delivered | src/reply.rs `withdraw` | unit | `withdrawn_ids_are_never_delivered` |
