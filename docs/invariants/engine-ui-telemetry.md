# Invariants: ardia-engine, ardia-ui, ardia-telemetry

Status: partial. ardia-telemetry, the pending-reply part of ardia-engine, and ardia-ui scale helpers are covered. The FFI boundary in ardia-engine (abi.rs, events.rs, bridge_event.rs) and the rest of ardia-ui are not yet mined.

Engine: the published prebuilt for key 95193fbdf9dc (release engine-95193fbdf9dc on ardia-browser/ardia) was downloaded and its SHA-256 verified against the published .sha256. Its Chromium Framework.framework is extracted under engine-cache/ and is available for `scripts/build-gpui-macos.sh --framework`. The scale tests do not need it.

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

## ardia-ui (scale)

| Invariant | Location | Status | Evidence |
| --- | --- | --- | --- |
| sanitize always returns a finite value inside the settings range (0.8..=1.5) and maps non-finite input to 1.0 | crates/ardia-ui/src/scale.rs `sanitize` | proptest (4000 cases) + unit | tests/invariants_scale.rs `sanitized_scale_is_always_finite_and_in_range`, `a_non_finite_scale_falls_back_to_one` |
| sanitize leaves in-range values unchanged | src/scale.rs `sanitize` | proptest (4000 cases) | `sanitize_leaves_in_range_values_alone` |
| snap_to_device returns a finite value within one device pixel of the input | src/scale.rs `snap_to_device` | proptest (4000 cases) | `snap_returns_a_finite_value_near_the_input` |
| snap_to_device returns the input unchanged for a non-finite or non-positive device scale | src/scale.rs `snap_to_device` | unit | `a_non_finite_or_non_positive_device_leaves_points_unchanged` |

## ardia-engine (types)

| Invariant | Location | Status | Evidence |
| --- | --- | --- | --- |
| Zero is refused for every engine id and view token | crates/ardia-engine/src/types.rs `engine_id!`, `ViewToken::from_raw` | unit | tests/invariants_types.rs `zero_is_refused_for_every_engine_id_and_view_token` |
| Every non-zero engine id round-trips and displays with its prefix | src/types.rs `engine_id!` | unit over sample values (not all u64) | `every_nonzero_engine_id_round_trips_and_displays_with_its_prefix` |
| raw_or_zero is zero only for None | src/types.rs `raw_or_zero` | unit | `raw_or_zero_is_zero_only_for_none` |
| Adoption maps 1 to Adopted, 2 to Busy, all other values in -1000..=1000 to Refused | src/types.rs `Adoption::from_raw` | exhaustive over -1000..=1000 | `adoption_maps_1_to_adopted_2_to_busy_and_everything_else_to_refused` |
