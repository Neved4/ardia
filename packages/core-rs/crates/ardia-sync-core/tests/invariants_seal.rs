//! Invariants for the sync file format (SyncKeys::seal / open): a payload round-trips; the file is
//! padded to a multiple of PADDING bytes plus the fixed header and tag; opening under a different
//! scope or file id is refused; a flipped byte is refused. Seeded inputs, not a proof.
use ardia_sync_core::{new_file_id, SyncKeys, LOCAL_SCOPE_TAG, MAGIC, NONCE_BYTES, PADDING, TAG_BYTES};
use ardia_sync_core::Error;

const ENTROPY: [u8; 32] = [0x42; 32];

fn keys() -> SyncKeys {
    SyncKeys::new(&ENTROPY)
}

#[test]
fn a_payload_round_trips_under_its_scope_and_file_id() {
    let k = keys();
    let scope = k.scope_tag("history");
    let id = new_file_id().unwrap();
    for len in [0usize, 1, 7, 100, 1000, 1500, 5000] {
        let payload: Vec<u8> = (0..len).map(|i| (i * 31 % 251) as u8).collect();
        let file = k.seal(&payload, &scope, &id).unwrap();
        let back = k.open(&file, &scope, &id).unwrap();
        assert_eq!(back.as_slice(), payload.as_slice(), "len {len}");
    }
}

#[test]
fn a_sealed_file_is_padded_to_the_padding_boundary() {
    let k = keys();
    let scope = k.scope_tag("history");
    let id = new_file_id().unwrap();
    for len in [0usize, 10, 1019, 1020, 1021, 2000] {
        let file = k.seal(&vec![1u8; len], &scope, &id).unwrap();
        let body = file.len() - MAGIC.len() - NONCE_BYTES - TAG_BYTES;
        assert_eq!(body % PADDING, 0, "len {len}: body {body} not a multiple of {PADDING}");
    }
}

#[test]
fn opening_under_a_different_scope_or_file_id_is_refused() {
    let k = keys();
    let id = new_file_id().unwrap();
    let file = k.seal(b"secret", &k.scope_tag("history"), &id).unwrap();
    assert_eq!(k.open(&file, &k.scope_tag("bookmarks"), &id).err(), Some(Error::Authentication));
    let other_id = new_file_id().unwrap();
    assert_eq!(k.open(&file, &k.scope_tag("history"), &other_id).err(), Some(Error::Authentication));
}

#[test]
fn a_flipped_byte_anywhere_in_the_sealed_file_is_refused() {
    let k = keys();
    let scope = k.scope_tag("history");
    let id = new_file_id().unwrap();
    let file = k.seal(b"payload bytes", &scope, &id).unwrap();
    for i in MAGIC.len()..file.len() {
        let mut bad = file.clone();
        bad[i] ^= 1;
        assert!(k.open(&bad, &scope, &id).is_err(), "byte {i} flipped was accepted");
    }
}

#[test]
fn a_file_with_the_wrong_magic_is_refused_as_a_format_error() {
    let k = keys();
    let scope = k.scope_tag("history");
    let id = new_file_id().unwrap();
    let mut file = k.seal(b"x", &scope, &id).unwrap();
    file[0] = b'X';
    assert_eq!(k.open(&file, &scope, &id).err(), Some(Error::Format));
}

#[test]
fn local_seal_round_trips_under_the_local_scope() {
    let k = keys();
    let id = new_file_id().unwrap();
    let file = k.seal_local(b"local data", &id).unwrap();
    assert_eq!(k.open_local(&file, &id).unwrap().as_slice(), b"local data");
    assert_eq!(LOCAL_SCOPE_TAG, "local");
}
