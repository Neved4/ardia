# Invariants: ardia-profile and ardia-theme

Verification: exhaustive loops over finite domains where noted, proptest elsewhere (not a proof), and counterexample tests marked `#[ignore]`. No Kani, Verus or Lean.

| Invariant | Location | Status | Evidence |
| --- | --- | --- | --- |
| Every value below 2^20 lies in the histogram bucket that names it, and bucket index is monotone | crates/ardia-profile/src/hist.rs | proved-exhaustive (us in 0..2^20) | `hist::tests::every_value_below_two_pow_twenty_lies_in_the_bucket_that_names_it` |
| Every byte of every colour channel round-trips through rgba8 and CSS | crates/ardia-theme/src/color.rs | proved-exhaustive (256 values x 4 channels) | `color::tests::every_byte_of_every_channel_round_trips_through_rgba8_and_css` |
| Eight-digit colours round-trip through CSS for every channel byte | crates/ardia-theme/src/theme_file.rs | proved-exhaustive (256 values x 4 channels) | `theme_file::tests::eight_digit_colours_round_trip_through_css_for_every_byte_of_every_channel` |
| Concentric layout identity holds for windows under 14 points | crates/ardia-theme/src/layout.rs | counterexample | `layout::tests::counterexample_concentric_identity_breaks_for_windows_under_fourteen_points` (ignored) |
| Unknown width gives no wider sidebar limit than a real narrow window | crates/ardia-theme/src/layout.rs | counterexample | `layout::tests::counterexample_unknown_width_gives_a_wider_sidebar_limit_than_a_real_narrow_window` (ignored) |
| A saved angle reloads to the same value | crates/ardia-theme/src/profile_theme.rs | counterexample | `profile_theme::tests::counterexample_a_saved_angle_drifts_by_an_ulp_on_reload` (ignored) |
| Number rules are checked before f32 rounding, not after | crates/ardia-theme/src/theme_file.rs | counterexample | `theme_file::tests::counterexample_number_rules_are_checked_after_f32_rounding` (ignored) |
| Theme-file and colour parsers accept the same text | crates/ardia-theme/src/theme_file.rs | counterexample | `theme_file::tests::counterexample_theme_file_and_colour_parsers_accept_the_same_text` (ignored) |
| Dropping an outer base guard does not clear a live inner guard | crates/ardia-theme/src/theme_file.rs | counterexample | `theme_file::tests::counterexample_an_outer_base_guard_drop_clears_a_live_inner_guard` (ignored) |
| A scaled size stays within its declared range | crates/ardia-theme/src/theme_look.rs | counterexample | `theme_look::tests::counterexample_a_scaled_size_can_leave_its_declared_range` (ignored) |
| A thread look is seen by every reader | crates/ardia-theme/src/theme_look.rs | counterexample | `theme_look::tests::counterexample_a_thread_look_is_seen_by_every_reader` (ignored) |
| Metric rules are checked before f32 rounding, not after | crates/ardia-theme/src/theme_look.rs | counterexample | `theme_look::tests::counterexample_metric_rules_are_checked_after_f32_rounding` (ignored) |
| A failed shutdown write does not block the retry | crates/ardia-profile/src/trace.rs | counterexample | `trace::tests::counterexample_a_failed_shutdown_write_blocks_the_retry` (ignored) |

Reproduce every counterexample: `CARGO_TARGET_DIR=<dir> scripts/agent/run --as profile-theme -- cargo test --no-fail-fast -p ardia-profile -p ardia-theme -- --ignored counterexample`. All 10 fail on this branch.

Not in this doc: `overhead::per_frame_and_per_span_cost` is an existing timing opt-in test (ignored by design, #4901), not an invariant.
