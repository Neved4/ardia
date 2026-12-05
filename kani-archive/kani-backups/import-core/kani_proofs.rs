//! Kani proofs for the import parsers. Each harness states its symbolic bound.
use crate::chromium_bookmarks::{chromium_bookmarks_with, Limits, ProfileFile};
use crate::error::ImportError;
use crate::html::{decode_entities, Scanner};
use crate::netscape_bookmarks::netscape_bookmarks_with;

/// Bound: 4 bytes, each drawn from {<, >, D, T, /}. No tag can open, so the result is always Err.
#[kani::proof]
#[kani::unwind(6)]
fn netscape_tokenizer_terminates_and_never_panics_on_4_bytes_of_tag_alphabet() {
    const ALPHABET: [u8; 5] = [b'<', b'>', b'D', b'T', b'/'];
    let mut buf = [0u8; 4];
    for slot in buf.iter_mut() {
        let index: usize = kani::any();
        kani::assume(index < ALPHABET.len());
        *slot = ALPHABET[index];
    }
    let result = netscape_bookmarks_with(ProfileFile::Bytes(&buf), &Limits::default());
    kani::assert(result == Err(ImportError::Unreadable), "no tag in this alphabet can open a bookmark");
}

/// Bound: 4 bytes over {<, a, /, >}. Each tag consumes at least 2 bytes, so 4 calls exhaust the input.
#[kani::proof]
fn scanner_yields_at_most_len_tags_on_4_bytes() {
    const ALPHABET: [u8; 4] = [b'<', b'a', b'/', b'>'];
    let mut buf = [0u8; 4];
    for slot in buf.iter_mut() {
        let index: usize = kani::any();
        kani::assume(index < ALPHABET.len());
        *slot = ALPHABET[index];
    }
    let text = core::str::from_utf8(&buf).unwrap();
    let mut scanner = Scanner::new(text);
    for _ in 0..4 {
        let _ = scanner.next_tag();
    }
    kani::assert(scanner.next_tag().is_none(), "after at most len calls the scanner is exhausted");
}

/// Bound: 6 bytes over {&, #, x, 6, 5, ;}. Decoding never grows the text.
#[kani::proof]
fn entity_decoding_never_grows_text_on_6_bytes() {
    const ALPHABET: [u8; 6] = [b'&', b'#', b'x', b'6', b'5', b';'];
    let mut buf = [0u8; 6];
    for slot in buf.iter_mut() {
        let index: usize = kani::any();
        kani::assume(index < ALPHABET.len());
        *slot = ALPHABET[index];
    }
    let text = core::str::from_utf8(&buf).unwrap();
    let decoded = decode_entities(text);
    kani::assert(decoded.len() <= text.len(), "decoded text is no longer than its input");
}

/// Bound: account file length symbolic in 0..=8 against a symbolic limit in 0..=8. Content is spaces,
/// so no parse can succeed; the only answers are TooLarge (over the limit) or Unreadable (not JSON).
#[kani::proof]
fn netscape_size_gate_is_exact_on_0_to_8_bytes() {
    let len: usize = kani::any();
    kani::assume(len <= 8);
    let max: usize = kani::any();
    kani::assume(max <= 8);
    let buf = [b' '; 8];
    let limits = Limits {
        max_input_bytes: max,
        ..Limits::default()
    };
    let result = netscape_bookmarks_with(ProfileFile::Bytes(&buf[..len]), &limits);
    if len > max {
        kani::assert(result == Err(ImportError::TooLarge), "over the limit is TooLarge");
    } else {
        kani::assert(result == Err(ImportError::Unreadable), "within the limit, blank text is Unreadable");
    }
}

/// Bound: an AccountBookmarks file of symbolic length 0..=8 (spaces) with a symbolic limit 0..=8.
/// Regression for the approved fix: an oversized or unreadable account file must be an error.
#[kani::proof]
fn chromium_account_file_is_never_silently_dropped_on_0_to_8_bytes() {
    let len: usize = kani::any();
    kani::assume(len <= 8);
    let max: usize = kani::any();
    kani::assume(max <= 8);
    let buf = [b' '; 8];
    let limits = Limits {
        max_input_bytes: max,
        ..Limits::default()
    };
    let result = chromium_bookmarks_with(ProfileFile::Missing, ProfileFile::Bytes(&buf[..len]), &limits);
    if len > max {
        kani::assert(result == Err(ImportError::TooLarge), "oversized account file is TooLarge");
    } else {
        kani::assert(result == Err(ImportError::Unreadable), "malformed account file is Unreadable");
    }
}

/// Bound: an AccountBookmarks file of 3 bytes over {{, }, x}. Every such input is malformed JSON or
/// lacks `roots`, so the result must be an error. The shared vector and the old code both let it through.
#[kani::proof]
fn chromium_account_file_of_3_structural_bytes_is_always_an_error() {
    const ALPHABET: [u8; 3] = [b'{', b'}', b'x'];
    let mut buf = [0u8; 3];
    for slot in buf.iter_mut() {
        let index: usize = kani::any();
        kani::assume(index < ALPHABET.len());
        *slot = ALPHABET[index];
    }
    let result = chromium_bookmarks_with(ProfileFile::Missing, ProfileFile::Bytes(&buf), &Limits::default());
    kani::assert(result == Err(ImportError::Unreadable), "malformed account file is an error");
}
