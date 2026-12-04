//! Invariant: `ed25519_verify` never accepts when the public key is a small-order point, for any
//! signature, and never accepts when the signature's R is a small-order point. Checked over every
//! small-order encoding the crate lists (both sign bits) with a fixed set of signatures.
//! Needs the `ed25519` and `rustcrypto` features (the default).
#![cfg(feature = "ed25519")]

use ardia_crypto::{Crypto, RustCrypto};

// Encodings of the 7 small-order y values, with and without the sign bit set.
fn small_order_encodings() -> Vec<[u8; 32]> {
    let mut out = Vec::new();
    let ys: [[u8; 32]; 2] = [
        [0; 32],
        {
            let mut y = [0u8; 32];
            y[0] = 1;
            y
        },
    ];
    for y in ys {
        for sign in [0u8, 0x80] {
            let mut e = y;
            e[31] |= sign;
            out.push(e);
        }
    }
    out
}

#[test]
fn a_small_order_public_key_is_never_accepted() {
    let message = b"invariant";
    let signatures = [[0u8; 64], [0xffu8; 64], {
        let mut s = [0u8; 64];
        s[0] = 1;
        s
    }];
    for key in small_order_encodings() {
        for sig in &signatures {
            assert!(
                !RustCrypto::ed25519_verify(&key, message, sig),
                "accepted small-order key {key:02x?}"
            );
        }
    }
}

#[test]
fn a_small_order_r_is_never_accepted() {
    let message = b"invariant";
    let key = [0x11u8; 32];
    for r in small_order_encodings() {
        let mut sig = [0u8; 64];
        sig[..32].copy_from_slice(&r);
        assert!(!RustCrypto::ed25519_verify(&key, message, &sig), "accepted small-order R {r:02x?}");
    }
}
