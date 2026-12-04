# Invariants: packages/core-rs (Rust cores, separate workspace, toolchain 1.100.0)

Status: partial. Only `ardia-crypto::wipe` is covered. The rest of core-rs (small_order, aes-gcm sealing, sync, import, update, shell migration, FFI crates) and packages/plugin-broker are not yet mined.

| Invariant | Location | Status | Evidence |
| --- | --- | --- | --- |
| wipe leaves every byte zero at every length 0..=512, and keeps the length | packages/core-rs/crates/ardia-crypto/src/lib.rs `wipe` | exhaustive over lengths 0..=512 (not every buffer content) + mutation-checked on the Apple branch (dropping the last byte fails the test) | packages/core-rs/crates/ardia-crypto/tests/invariants_wipe.rs `wipe_zeroes_every_byte_at_every_length_up_to_512` |

Coverage gap: this machine is Apple, so only the `apple::erase` branch of `wipe` runs here. The `zeroize` branch (non-Apple) is not exercised by this test on macOS and needs a Linux or Windows run to check.
