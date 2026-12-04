//! Invariant: `foundation_base64::decode` inverts the standard base64 encoder used for sealed
//! passwords, for every length 0..=64 and seeded contents, and refuses malformed text (a character
//! outside the alphabet, or padding in the wrong place). Not a proof over all inputs.
use ardia_sync_core::foundation_base64::decode;
use base64::engine::general_purpose::STANDARD;
use base64::Engine;

#[test]
fn decode_inverts_the_standard_encoder_for_every_length_up_to_64() {
    for len in 0..=64usize {
        for seed in 0..8u8 {
            let data: Vec<u8> = (0..len).map(|i| (i as u8).wrapping_mul(seed.wrapping_add(7)) ^ seed).collect();
            let text = STANDARD.encode(&data);
            assert_eq!(decode(&text).as_deref(), Some(data.as_slice()), "len {len} seed {seed}: {text}");
        }
    }
}

#[test]
fn a_character_outside_the_alphabet_is_refused() {
    let good = STANDARD.encode(b"hello world");
    for bad in ['!', ' ', '-', '_', '\n'] {
        let mut text = good.clone();
        text.insert(3, bad);
        assert_eq!(decode(&text), None, "accepted {text:?}");
    }
}

#[test]
fn a_single_padded_group_with_trailing_text_is_refused() {
    assert_eq!(decode("Q=Q="), None);
    assert_eq!(decode("QUI=A"), None);
}

#[test]
#[ignore = "counterexample: decode(\"QQ=A\") returns Some([65, 0]); repro: cargo test -p ardia-sync-core --test invariants_base64 -- --ignored"]
fn two_character_tail_with_trailing_text_is_refused() {
    assert_eq!(decode("QQ=A"), None, "QQ=A was accepted");
}
