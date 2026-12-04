//! Invariants for the signed Linux update manifest: a manifest is accepted only with a valid Ed25519
//! signature from the expected key; a tampered manifest, a signature from another key, and a signature
//! of the wrong length are all refused; a manifest over the size limit is refused before any check.
//! Uses a generated key pair, so the signature path is exercised for real. Seeded, not a proof.
use ardia_crypto::RustCrypto;
use ardia_update_core::{verify_linux_manifest, UpdateError, LINUX_MANIFEST_HEADER, MAX_MANIFEST_BYTES};
use ed25519_dalek::{Signer, SigningKey};

fn manifest_text(version: &str) -> String {
    format!("{LINUX_MANIFEST_HEADER}\nversion {version}\n")
}

#[test]
fn a_manifest_signed_by_the_expected_key_is_accepted() {
    let sk = SigningKey::from_bytes(&[7u8; 32]);
    let pk = sk.verifying_key().to_bytes();
    let text = manifest_text("0.2.48");
    let sig = sk.sign(text.as_bytes()).to_bytes();
    let parsed = verify_linux_manifest::<RustCrypto>(&pk, text.as_bytes(), &sig).expect("valid signature");
    assert_eq!(parsed.version, "0.2.48");
}

#[test]
fn a_tampered_manifest_is_refused_with_a_signature_error() {
    let sk = SigningKey::from_bytes(&[7u8; 32]);
    let pk = sk.verifying_key().to_bytes();
    let text = manifest_text("0.2.48");
    let sig = sk.sign(text.as_bytes()).to_bytes();
    let tampered = manifest_text("0.2.49");
    assert_eq!(
        verify_linux_manifest::<RustCrypto>(&pk, tampered.as_bytes(), &sig).err(),
        Some(UpdateError::Signature)
    );
}

#[test]
fn a_signature_from_another_key_is_refused() {
    let signer = SigningKey::from_bytes(&[9u8; 32]);
    let expected = SigningKey::from_bytes(&[7u8; 32]).verifying_key().to_bytes();
    let text = manifest_text("0.2.48");
    let sig = signer.sign(text.as_bytes()).to_bytes();
    assert_eq!(
        verify_linux_manifest::<RustCrypto>(&expected, text.as_bytes(), &sig).err(),
        Some(UpdateError::Signature)
    );
}

#[test]
fn a_signature_of_the_wrong_length_is_refused() {
    let sk = SigningKey::from_bytes(&[7u8; 32]);
    let pk = sk.verifying_key().to_bytes();
    let text = manifest_text("0.2.48");
    assert_eq!(
        verify_linux_manifest::<RustCrypto>(&pk, text.as_bytes(), &[0u8; 63]).err(),
        Some(UpdateError::Signature)
    );
}

#[test]
fn a_manifest_over_the_size_limit_is_refused_before_any_check() {
    let pk = [0u8; 32];
    let big = vec![b'a'; MAX_MANIFEST_BYTES + 1];
    assert_eq!(
        verify_linux_manifest::<RustCrypto>(&pk, &big, &[0u8; 64]).err(),
        Some(UpdateError::TooLarge)
    );
}
