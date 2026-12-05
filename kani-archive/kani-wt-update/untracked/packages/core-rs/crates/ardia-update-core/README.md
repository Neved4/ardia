# ardia-update-core

Update manifest and version logic for the Ardia Linux and Windows updaters.

## Kani proofs

Kani harnesses live in `#[cfg(kani)]` modules at the end of `src/version.rs`,
with a test-only helper in `src/kani_support.rs`. They do not change production
code.

Run one harness from `packages/core-rs`:

```sh
cargo kani -p ardia-update-core --harness <name>
```

Each run is capped at 300 seconds. Kani 0.68.0 with CBMC 6.11.0, toolchain
`nightly-2026-08-21`.

### Harnesses

Times are wall-clock from the final sequential run on the final code. "Bound" says what the
harness covers; "unwind" is the loop bound given to CBMC.

| Harness | Bound | Result | Time |
|---|---|---|---|
| `number_accepts_exactly_one_ascii_digit` | 1 symbolic ASCII byte, unwind 4 | pass | 5 s |
| `nightly_sorts_before_its_stable_struct` | 4 symbolic `u32` fields on `Version` structs, no string code | pass | 1 s |
| `ordering_is_antisymmetric` | 2 symbolic `Version` structs | pass | 1 s |
| `parse_stable_fixed` | concrete `"1.2.3"`, unwind 8 | pass | 8 s |
| `not_newer_is_at_or_below_installed` | 2 symbolic `Version` structs with `nightly: None` | pass | 1 s |
| `check_offer_accepts_newer_stable` | concrete `"1.2.4"` over `"1.2.3"`, unwind 8 | pass | 12 s |
| `check_offer_refuses_equal_version` | concrete `"1.2.3"` over `"1.2.3"`, unwind 8 | pass | 13 s |

Results are for the final code in this commit. Re-run each harness after any edit.

### Not covered: symbolic parsing

Symbolic parsing is not covered by these proofs. Under CBMC, `str::from_utf8`
on symbolic bytes, `str::find`, `str::split`, and `strip_prefix` all unwind
their internal loops (`memchr`, `memcmp`, `CharSearcher`). Symbolic inputs to
`Version::parse` and `parse_linux_manifest` timed out at 300 seconds. Concrete
inputs containing a `-` (the nightly form) timed out too, and so did concrete
manifests of 4096 bytes, and concrete manifests with several package lines.
Only the concrete `"1.2.3"` parse is covered (`parse_stable_fixed`).

Not covered, because they timed out at 300 seconds: `Version::parse` on
symbolic input and on the nightly form; `parse_linux_manifest` with
`TooLarge` at 4096 bytes; malformed manifests (missing final newline,
out-of-order packages, oversized package size). Their harnesses were removed
rather than left unverified.

Parse-level coverage comes from the unit tests in `src/version.rs`, and the
vector tests in `tests/vectors.rs`.

### Unsafe in test code

`src/kani_support.rs` uses `from_utf8_unchecked` in `ascii()`. It is compiled
only under `cfg(kani)`, is marked `#[allow(unsafe_code)]`, and asserts that its
input is all ASCII before the call. ASCII bytes are valid UTF-8, so the call is
sound.

## Tests

```sh
cargo test -p ardia-update-core
cargo clippy -p ardia-update-core --all-targets -- -D warnings
cargo fmt -p ardia-update-core -- --check
```
