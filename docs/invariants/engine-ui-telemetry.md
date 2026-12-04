# Invariants: ardia-engine, ardia-ui, ardia-telemetry

Status: partial. Only ardia-telemetry is covered so far. ardia-engine and ardia-ui are not yet mined.

Verification: proptest (2000 cases per property, not a proof). Mutation check: breaking the length cap in `scrub_text` makes `scrubbed_text_fits_the_cap` fail.

| Invariant | Location | Status | Evidence |
| --- | --- | --- | --- |
| Scrubbed text never exceeds its cap | crates/ardia-telemetry/src/sanitize.rs `scrub_text` | proptest (2000 cases) + mutation-checked | tests/invariants_sanitize.rs `scrubbed_text_fits_the_cap` |
| Scrubbed text contains no control characters | src/sanitize.rs `scrub_text` | proptest (2000 cases) | `scrubbed_text_is_one_line_without_control_characters` |
| Cleaned properties keep only valid keys and scalar values | src/sanitize.rs `clean_properties` | proptest (2000 cases) | `cleaned_properties_keep_only_valid_keys_and_scalar_values` |
| Only loopback http endpoints are accepted for tests | src/lib.rs `test_endpoint` | proptest (2000 cases) + unit | `only_loopback_http_endpoints_are_accepted`, `an_endpoint_outside_the_isolated_loopback_is_refused` |
| A non-empty consent epoch round-trips; an empty one is no consent | src/consent.rs `Consent::from_epoch` | proptest + unit | `a_consent_epoch_round_trips`, `an_empty_consent_epoch_is_no_consent` |
