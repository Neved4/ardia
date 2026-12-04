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

## ardia-crypto: AES-256-GCM (RustCrypto backend)

| Invariant | Location | Status | Evidence |
| --- | --- | --- | --- |
| seal then open round-trips for many lengths and inputs | packages/core-rs/crates/ardia-crypto/src/rustcrypto.rs `aes256gcm_seal`, `aes256gcm_open` | seeded (60 inputs) | tests/invariants_aead.rs `seal_then_open_round_trips_for_many_lengths_and_inputs` |
| A flipped ciphertext or tag byte is always refused | same | exhaustive over every byte of one sealed message | `a_flipped_ciphertext_or_tag_byte_is_refused` |
| A wrong AAD, key or nonce is refused | same | unit | `a_wrong_aad_key_or_nonce_is_refused` |
| The in-place seal gives the same bytes as the one-shot seal, and leaves the prefix alone | same, `aes256gcm_seal_in_place` | seeded (40 inputs) + mutation-checked (a corrupted in-place tag fails 1 test) | `the_in_place_seal_matches_the_one_shot_seal` |
| The in-place open gives the same plaintext as the one-shot open | same, `aes256gcm_open_in_place` | seeded (40 inputs) | `the_in_place_open_matches_the_one_shot_open` |

Note: these are crate-level checks on the RustCrypto backend only. The BoringSSL backend (Chromium build) is not tested here.

## ardia-sync-core: recovery phrase

| Invariant | Location | Status | Evidence |
| --- | --- | --- | --- |
| entropy(phrase(e)) == e for every entropy tried | packages/core-rs/crates/ardia-sync-core/src/phrase.rs `phrase`, `entropy` | seeded (500 entropies, not all 2^256) | tests/invariants_phrase.rs `phrase_then_entropy_round_trips_for_many_entropies` |
| A phrase with the wrong word count is refused with WordCount | src/phrase.rs `entropy` | unit | `a_phrase_with_the_wrong_word_count_is_refused` |
| Replacing any one word with a different word is refused | src/phrase.rs `entropy` (checksum) | exhaustive over all 24 positions for one phrase + mutation-checked (disabling the checksum fails 1 test) | `replacing_any_one_word_with_a_different_word_is_refused` |

Note: the single-word check is for one phrase. The 8-bit checksum means a random multi-word change is caught with probability about 255/256, not always, so the "always" claim is only for single-word changes on the phrase tested.
