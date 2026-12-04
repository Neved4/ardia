# Invariants: packages/core-rs (Rust cores, separate workspace, toolchain 1.100.0)

Status: partial. Only `ardia-crypto::wipe` is covered. The rest of core-rs (small_order, aes-gcm sealing, sync, import, update, shell migration, FFI crates) and packages/plugin-broker are not yet mined.

| Invariant | Location | Status | Evidence |
| --- | --- | --- | --- |
| wipe leaves every byte zero at every length 0..=512, and keeps the length | packages/core-rs/crates/ardia-crypto/src/lib.rs `wipe` | exhaustive over lengths 0..=512 (not every buffer content) + mutation-checked on the Apple branch (dropping the last byte fails the test) | packages/core-rs/crates/ardia-crypto/tests/invariants_wipe.rs `wipe_zeroes_every_byte_at_every_length_up_to_512` |

Coverage gap: this machine is Apple, so only the `apple::erase` branch of `wipe` runs here. The `zeroize` branch (non-Apple) is not exercised by this test on macOS and needs a Linux or Windows run to check.

## ardia-crypto: small-order keys and R

| Invariant | Location | Status | Evidence |
| --- | --- | --- | --- |
| ed25519_verify never accepts a small-order public key, for any signature | packages/core-rs/crates/ardia-crypto/src/rustcrypto.rs `ed25519_verify`, src/small_order.rs | outcome test over every listed small-order encoding (both sign bits) and 3 signatures | packages/core-rs/crates/ardia-crypto/tests/invariants_small_order.rs `a_small_order_public_key_is_never_accepted` |
| ed25519_verify never accepts a small-order R | same | outcome test over every listed encoding | `a_small_order_r_is_never_accepted` |

Mutation finding: removing the explicit small-order guard in `rustcrypto.rs` does NOT fail these tests. `ed25519-dalek`'s `verify_strict` already rejects these inputs, so the guard is defence in depth. The tests check the outcome, not the guard, so they cannot show the guard itself is needed. Recorded as outcome-verified, not guard-verified.
