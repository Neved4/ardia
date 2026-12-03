# Implicit invariants in ardia-profile and ardia-theme

This table lists invariants mined from assertions, unwraps, comments, sentinel constants, parse and serialize paths and file-format rules in `crates/ardia-profile` and `crates/ardia-theme`. Status is one of:

- proved: checked by a test that covers the whole domain (exhaustive) or a stated sample (randomized, with the case count given in the method column).
- counterexample: a failing test exists, marked `#[ignore]`, with the reproduction in its reason string. Run it with `cargo test -p <crate> --test invariants -- --ignored`.
- unproven: no test yet. The method column says why.

Test files: `crates/ardia-profile/tests/invariants.rs` and `crates/ardia-theme/tests/invariants.rs`. Randomized checks use proptest (already a dev dependency of ardia-theme). The profile crate uses deterministic linear congruential sampling and exhaustive loops, so it adds no dependency.

| invariant | location (file:line) | status | method |
| --- | --- | --- | --- |
| `bucket_of` is monotone non-decreasing in microseconds | crates/ardia-profile/src/hist.rs:72-81 | proved | exhaustive over 0..2^20, plus boundary values around every power of two |
| every value below 2^36 lies inside `bucket_range(bucket_of(v))` | crates/ardia-profile/src/hist.rs:72-92 | proved | exhaustive over 0..2^20, boundary values, 200k pseudo-random values below 2^36 |
| every value lies inside its bucket range (no clamp escape) | crates/ardia-profile/src/hist.rs:77-79, 83-92 | counterexample | the top bucket clamps values of 2^36 and above, so `bucket_range(bucket_of(2^36))` is `(2^36 - 2^33, 2^36)` and excludes 2^36 |
| bucket ranges partition the index space and `bucket_of(low) == index` | crates/ardia-profile/src/hist.rs:83-92 | proved | all 140 buckets, contiguity and inverse check |
| percentile is monotone in the quantile, bounded by max, and `percentile(1.0) == max` | crates/ardia-profile/src/hist.rs:115-135 | proved | 300 random histograms of 1 to 64 samples, 21 quantiles each |
| snapshot count equals the sum of bucket counts | crates/ardia-profile/src/hist.rs:55-63 | proved | same random histograms as the percentile row |
| `sum_us` equals the sum of recorded values | crates/ardia-profile/src/hist.rs:43-50, 147-163 | counterexample | `sum_us` is a wrapping u64. After `record_us(u64::MAX)` and `record_us(2)`, `sum_us` is 1, so `mean_us` is 0 |
| span, frame slot, frame metric and input kind discriminants equal their `ALL` index | crates/ardia-profile/src/names.rs:1-40, 134-160 | proved | exhaustive over each `ALL` list, also `from_index` round trip |
| `Span::COUNT` is at most 254, so sentinels 254 and 255 never name a span | crates/ardia-profile/src/record.rs:26-27 | proved | compile-time const assertion |
| span names and `field_name` outputs are pairwise distinct | crates/ardia-profile/src/names.rs:36-72, 105-112 | proved | set insertion over every `Span` variant |
| frame and input trace names are pairwise distinct across slots | crates/ardia-profile/src/names.rs:119-160 | proved | set insertion over all slot, metric and kind combinations |
| `latency_band` is monotone and matches the `LATENCY_BANDS_US` thresholds | crates/ardia-profile/src/record.rs:633-640 | proved | exhaustive over 0..120000 microseconds |
| `CURRENT_SPAN` is restored in LIFO order by nested guards | crates/ardia-profile/src/record.rs:224-290 | proved | nested guard test (`current_span_is_restored_in_lifo_order`) |
| `CURRENT_SPAN` is clear once all guards drop, in any drop order | crates/ardia-profile/src/record.rs:224-290 | counterexample | guards are assumed to drop LIFO. Dropping `a` then `b` leaves `current_span() == Some(OmniboxQuery)` |
| culprit label indices fit the 16 bit tag space | crates/ardia-profile/src/record.rs:28, 156-170, 198-208 | unproven | `MAX_LABELS` is 512, which is below 2^16, so the bound holds by inspection. The encoder is `pub(crate)` and has no test |
| theme hex colours (3, 6 and 8 digits) decode exactly and survive `to_hex` | crates/ardia-theme/src/theme_file.rs:166-198, crates/ardia-theme/src/color.rs:116-150 | proved | 2000 random RGB triples through proptest, plus a `to_hex` round trip on random colours |
| `channel` accepts exactly canonical decimal 0 to 255 | crates/ardia-theme/src/theme_file.rs:134-144 | proved | every value 0 to 999 in three spellings (plain, leading zero, zero padded) |
| alpha grammar (`0`, `1`, `.5`, `1.00`, rejects `1.5`, `0.`, `1e0`) | crates/ardia-theme/src/theme_file.rs:146-158 | proved | 18 fixed spellings, both accepted and rejected |
| numeric roles accept exactly finite values in the documented range | crates/ardia-theme/src/theme_file.rs:212-217 | counterexample | the f64 value is cast to f32 before the range test. `{"dark":{"grain":1.00000001}}` gives `Number(1.0)` with no problem. Values in the proved range pass proptest (2000 cases) |
| theme colour parser and general colour parser accept the same strings | crates/ardia-theme/src/theme_file.rs:166-198, crates/ardia-theme/src/color.rs:120-130, 462-511 | counterexample | `RgbaColor::parse("rgb(1,2,3,0.5)")` and `"#f00f"` are accepted, `theme_color` rejects both |
| `RgbaColor::parse` yields channels in 0 to 1 | crates/ardia-theme/src/color.rs:488-511 | counterexample | no range check on `rgb()` channels. `RgbaColor::parse("rgb(300,0,0)").r` is 300/255 |
| duplicate JSON keys are rejected or reported | crates/ardia-theme/src/theme_file.rs:221-279 | counterexample | serde_json keeps the last value silently. `{"dark":{"card":"#000000"},"dark":{}}` gives no problem |
| `parse_theme_file` never panics, and yields roles exactly when the document is a JSON object | crates/ardia-theme/src/theme_file.rs:221-231 | proved | 3000 random strings (proptest) against a serde_json oracle |
| integral JSON numbers within the safe range serialize as exact integers, non-finite values become null | crates/ardia-theme/src/json.rs:1-25 | proved | proptest over the safe integer range (2000 cases) and NaN and infinities |
| colour contrast ratio lies in [1, 21] and is symmetric | crates/ardia-theme/src/color.rs:199-213, 327-330 | proved | proptest over opaque colour pairs (2000 cases) |
| grain lookup wraps with period `TILE_SIDE` on both axes, including negative coordinates | crates/ardia-theme/src/grain.rs:138-141 | proved | proptest over -5000..5000 for all four textures |
| `tab_widths` returns one width per tab, each within 0 to `TAB_WIDTH` | crates/ardia-theme/src/layout.rs:543-580 | proved | proptest, up to 11 tabs, room up to 4000 points |
| `tab_widths` fits the room when the tabs' minimums fit | crates/ardia-theme/src/layout.rs:543-580 | proved | proptest with the precondition held plus gaps at most room (2000 cases) |
| font family name is 1 to 64 characters with no outer whitespace | crates/ardia-theme/src/theme_look.rs:99-104, 151-156 | unproven | rule is clear from the code. No test yet |
| SF Symbol names use lowercase letters, digits and dots, with no empty part | crates/ardia-theme/src/theme_look.rs:106-114 | unproven | no test yet |
| font weights are exactly the nine strings 100 to 900 | crates/ardia-theme/src/theme_look.rs:34-35, 200 | unproven | no test yet |
| `set_base_theme` bumps the revision only when the theme changes | crates/ardia-theme/src/theme_file.rs:316-327 | unproven | global state (`BASE`, `REVISION`) shared across tests, so a test needs isolation first |
| `valid_page_frame` accepts exactly 0 to 12 | crates/ardia-theme/src/layout.rs:39-41 | unproven | trivial by inspection, no test yet |
| spring response reaches 1 and starts at 0 | crates/ardia-theme/src/motion.rs:175-198 | unproven | no test yet. The `seconds <= 0` branch returns 0 by construction |

## Reproducing the counterexamples

```
cargo test -p ardia-profile --test invariants -- --ignored
cargo test -p ardia-theme --test invariants -- --ignored
```

Each ignored test fails on the current tree. The reason string on each `#[ignore]` attribute gives the input and the observed value.

## Notes

- The two colour parsers disagree. The table records the difference and does not say which parser is right.
- `channel` trims whitespace, so `rgb( 1 , 2 , 3 )` is accepted. This matches the code but no spec says so.
