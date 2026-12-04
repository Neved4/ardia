//! Invariants for the signed Windows manifest: a manifest signed by the expected key is accepted;
//! a tampered manifest is refused with Signature; and an update whose build is not newer than the
//! installed build is refused with NotNewer. Uses a generated key pair. Seeded, not a proof.
use ardia_crypto::RustCrypto;
use ardia_update_core::{verify_windows_manifest, verify_windows_update, UpdateError, WindowsCpu};
use ed25519_dalek::{Signer, SigningKey};

const PREFIX: &str = "https://updates.example.test/win/";

fn manifest(version: &str, build: u64) -> String {
    let sha = "a".repeat(64);
    format!(
        "{{\"version\":\"{version}\",\"build\":{build},\"x64\":{{\"url\":\"{PREFIX}Ardia-{version}-x64.exe\",\"sha256\":\"{sha}\",\"bytes\":1024}}}}"
    )
}

#[test]
fn a_manifest_signed_by_the_expected_key_is_accepted() {
    let sk = SigningKey::from_bytes(&[5u8; 32]);
    let pk = sk.verifying_key().to_bytes();
    let text = manifest("0.2.48", 4800);
    let sig = sk.sign(text.as_bytes()).to_bytes();
    let parsed = verify_windows_manifest::<RustCrypto>(&pk, text.as_bytes(), &sig, PREFIX).expect("valid");
    assert_eq!(parsed.build, 4800);
}

#[test]
fn a_tampered_manifest_is_refused_with_a_signature_error() {
    let sk = SigningKey::from_bytes(&[5u8; 32]);
    let pk = sk.verifying_key().to_bytes();
    let text = manifest("0.2.48", 4800);
    let sig = sk.sign(text.as_bytes()).to_bytes();
    let tampered = manifest("0.2.48", 9999);
    assert_eq!(
        verify_windows_manifest::<RustCrypto>(&pk, tampered.as_bytes(), &sig, PREFIX).err(),
        Some(UpdateError::Signature)
    );
}

#[test]
fn an_update_whose_build_is_not_newer_is_refused() {
    let sk = SigningKey::from_bytes(&[5u8; 32]);
    let pk = sk.verifying_key().to_bytes();
    let text = manifest("0.2.48", 4800);
    let sig = sk.sign(text.as_bytes()).to_bytes();
    for installed in [4800u64, 4801, 9000] {
        assert_eq!(
            verify_windows_update::<RustCrypto>(&pk, text.as_bytes(), &sig, PREFIX, WindowsCpu::X64, installed).err(),
            Some(UpdateError::NotNewer),
            "installed build {installed}"
        );
    }
    assert!(verify_windows_update::<RustCrypto>(&pk, text.as_bytes(), &sig, PREFIX, WindowsCpu::X64, 4799).is_ok());
}
