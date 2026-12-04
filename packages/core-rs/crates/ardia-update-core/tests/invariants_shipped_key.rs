//! Invariant: the shipped Linux update public key is a valid Ed25519 point and not a weak (small-order)
//! key, so it can verify a real signature and cannot be forged with a trivial one. Checks the constant
//! the binary ships. This does not check where the key came from or who holds the private half.
use ardia_crypto::{Crypto, RustCrypto};
use ardia_update_core::LINUX_UPDATE_PUBLIC_KEY;
use ed25519_dalek::VerifyingKey;

#[test]
fn the_shipped_linux_update_key_is_a_valid_non_weak_ed25519_point() {
    let key = VerifyingKey::from_bytes(&LINUX_UPDATE_PUBLIC_KEY)
        .expect("the shipped key must decode as an Ed25519 point");
    assert!(!key.is_weak(), "the shipped key is a small-order point");
}

#[test]
fn the_shipped_key_rejects_a_zero_signature() {
    assert!(!RustCrypto::ed25519_verify(&LINUX_UPDATE_PUBLIC_KEY, b"any manifest", &[0u8; 64]));
}
