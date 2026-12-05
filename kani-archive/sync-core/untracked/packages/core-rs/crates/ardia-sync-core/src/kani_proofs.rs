//! Kani proofs for base32 encoding and tag recognition.
//!
//! Scope: `base32_encode` and `is_tag` only. The crate has no base32 decoder,
//! so no encode/decode round-trip is claimed.
//!
//! Bounds:
//! - `base32_encode`: 1 and 2 symbolic input bytes (fixed-length arrays).
//! - `is_tag`: 25 and 27 symbolic input bytes, restricted to valid UTF-8
//!   (a `&str` cannot hold invalid UTF-8). Only the length check is exercised
//!   by these harnesses; no 26-byte equivalence proof is attempted.
//!
//! Alphabet oracle: `in_base32_alphabet` is a range-based classifier written
//! here (`a`-`z` and `2`-`7`). It is not a copy of the production `ALPHABET`
//! table, and it checks the same 32-symbol set without a lookup.
#![cfg(kani)]

use crate::{base32_encode, is_tag};

fn in_base32_alphabet(byte: u8) -> bool {
    matches!(byte, b'a'..=b'z' | b'2'..=b'7')
}

/// Encoded length for `n` input bytes: ceil(8n / 5).
fn expected_len(n: usize) -> usize {
    (8 * n).div_ceil(5)
}

/// Property: for 1 symbolic byte, output has ceil(8/5) = 2 characters, all in the alphabet.
#[kani::proof]
#[kani::unwind(8)]
fn base32_encode_one_byte_length_and_alphabet() {
    let data: [u8; 1] = kani::any();
    let out = base32_encode(&data);
    assert_eq!(out.len(), expected_len(1));
    assert!(out.bytes().all(in_base32_alphabet));
}

/// Property: for 2 symbolic bytes, output has ceil(16/5) = 4 characters, all in the alphabet.
#[kani::proof]
#[kani::unwind(8)]
fn base32_encode_two_bytes_length_and_alphabet() {
    let data: [u8; 2] = kani::any();
    let out = base32_encode(&data);
    assert_eq!(out.len(), expected_len(2));
    assert!(out.bytes().all(in_base32_alphabet));
}

/// Property: any 25-byte UTF-8 string is rejected by `is_tag`.
#[kani::proof]
#[kani::unwind(28)]
fn is_tag_rejects_any_25_byte_input() {
    let bytes: [u8; 25] = kani::any();
    if let Ok(name) = core::str::from_utf8(&bytes) {
        kani::cover!(name.len() == 25);
        assert!(!is_tag(name));
    }
}

/// Property: any 27-byte UTF-8 string is rejected by `is_tag`.
#[kani::proof]
#[kani::unwind(28)]
fn is_tag_rejects_any_27_byte_input() {
    let bytes: [u8; 27] = kani::any();
    if let Ok(name) = core::str::from_utf8(&bytes) {
        kani::cover!(name.len() == 27);
        assert!(!is_tag(name));
    }
}
