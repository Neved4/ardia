//! Test-only helpers for the Kani harnesses. This module exists only under
//! `cfg(kani)` and never ships.

/// Views a byte slice as `&str` without UTF-8 validation.
///
/// Soundness: `from_utf8_unchecked` is sound when the bytes are valid UTF-8.
/// Every byte in the ASCII range (0..=0x7f) is valid UTF-8 on its own, so an
/// all-ASCII slice is valid UTF-8. The assert below checks that at run time,
/// so the function is sound for any caller. Harnesses also constrain their
/// symbolic bytes with `kani::assume(byte.is_ascii())` before calling it.
pub(crate) fn ascii(bytes: &[u8]) -> &str {
    assert!(bytes.is_ascii(), "ascii() requires ASCII bytes");
    // SAFETY: the assert above guarantees every byte is 0..=0x7f, and any
    // ASCII-only byte sequence is valid UTF-8.
    unsafe { core::str::from_utf8_unchecked(bytes) }
}
