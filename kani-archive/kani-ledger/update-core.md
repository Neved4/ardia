
## check_offer Stable proof attempt (blocked)

| harness | bound | property | result | time | negative control |
|---|---|---|---|---|---|
| check_offer_stable_never_accepts_older_3_bytes | 3 bytes, alphabet `0-9` and `.`, installed `1.2.3`, Stable | accepted candidate is strictly newer than installed | not run (toolchain blocked) | n/a | not run |

Findings:
- `Version::parse` needs `major.minor.patch` (at least 5 bytes). Every 3-byte candidate fails to parse, so this harness is vacuous at its bound. It must not count.
- Kani 0.68.0 cannot run: `nightly-2026-08-21-aarch64-apple-darwin` under `/Users/darwin/.local/share/rustup/toolchains/` has only `cargo` in `bin/` and no `librustc_driver` in `lib/`. `kani-compiler -vV` aborts.
- Needs `CARGO` set to the 1.100.0 toolchain cargo for `cargo metadata` to start.

## check_offer Stable proof, 5-byte bound (timeout)

| harness | bound | property | result | time | negative control |
|---|---|---|---|---|---|
| check_offer_stable_never_accepts_older_5_bytes | 5 bytes `d.d.d`, digits only, installed `1.2.3`, Stable | accepted candidate is strictly newer than installed | timeout (300 s, not raised) | 300 s | not run (stopped on timeout, per owner) |

Notes:
- Toolchain: `nightly-2026-08-21` now has `rustc` and `librustc_driver`. Kani 0.68.0 starts with `CARGO` set to the 1.100.0 cargo.
- The solver spent the budget unwinding `core::str::from_utf8` (`run_utf8_validation`, iterations past 2790). The bounded string is built from a byte array, and validation is not bounded by the harness. The next step would be to avoid `from_utf8` (for example, by building the candidate as a fixed set of digit variants) or to shrink the harness. Neither has been tried. Not done without owner approval.
