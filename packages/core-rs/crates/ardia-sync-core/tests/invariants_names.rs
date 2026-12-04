//! Invariants for sync file names: base32 tags have the fixed length TAG_LENGTH and use only the
//! 32-letter alphabet; a generated file name classifies back to its id; names that are not tags are
//! never classified as files. Exhaustive over lengths 0..=64 and a seeded set of ids.
use ardia_sync_core::{base32_encode, is_tag, TAG_LENGTH};
use ardia_sync_core::vault::{classify, file_name, Name};

#[test]
fn base32_output_has_the_expected_length_and_alphabet() {
    for len in 0..=64usize {
        let data: Vec<u8> = (0..len).map(|i| (i * 37 + 11) as u8).collect();
        let out = base32_encode(&data);
        assert_eq!(out.len(), (len * 8).div_ceil(5), "len {len}");
        assert!(out.bytes().all(|b| b.is_ascii_lowercase() || (b'2'..=b'7').contains(&b)), "{out}");
    }
}

#[test]
fn a_16_byte_tag_encodes_to_the_fixed_tag_length_and_is_a_tag() {
    for seed in 0..200u32 {
        let data: Vec<u8> = (0..16).map(|i| (seed as u8).wrapping_mul(i as u8 + 3)).collect();
        let out = base32_encode(&data);
        assert_eq!(out.len(), TAG_LENGTH);
        assert!(is_tag(&out), "{out}");
    }
}

#[test]
fn a_generated_file_name_classifies_back_to_its_id() {
    let id = base32_encode(&[1u8; 16]);
    assert_eq!(classify(&file_name(&id)), Name::File(id.clone()));
}

#[test]
fn names_that_are_not_tags_are_never_files() {
    let id = base32_encode(&[2u8; 16]);
    let not_tags = [
        format!("{id}.txt"),
        format!("{}.nns", &id[..TAG_LENGTH - 1]),
        format!("{id}X.nns"),
        format!("{}1.nns", &id[..TAG_LENGTH - 1]),
        ".nns".to_string(),
        String::new(),
    ];
    for name in not_tags {
        assert_eq!(classify(&name), Name::Other, "{name:?} was classified as a file");
    }
}
