//! Invariant: `atob` inverts `btoa` for every byte value and every length 0..=40 with seeded
//! contents, so a payload sent to a plugin comes back exactly. Bytes outside 0..=255 are refused by
//! `btoa` (None). Not a proof over all inputs.
use ardia_plugin_host::base64::{atob, btoa};

fn units(bytes: &[u8]) -> Vec<u16> {
    bytes.iter().map(|&b| u16::from(b)).collect()
}

#[test]
fn atob_inverts_btoa_for_every_byte_value_and_short_length() {
    for byte in 0..=255u8 {
        let encoded = btoa(&units(&[byte])).expect("a byte encodes");
        assert_eq!(atob(&units(encoded.as_bytes())).as_deref(), Some(&*char::from(byte).to_string()), "byte {byte}");
    }
    for len in 0..=40usize {
        for seed in 0..6u8 {
            let data: Vec<u8> = (0..len).map(|i| (i as u8).wrapping_mul(seed.wrapping_add(31)) ^ seed).collect();
            let encoded = btoa(&units(&data)).expect("bytes encode");
            let decoded = atob(&units(encoded.as_bytes())).expect("own output decodes");
            let back: Vec<u8> = decoded.chars().map(|c| c as u8).collect();
            assert_eq!(back, data, "len {len} seed {seed}");
        }
    }
}

#[test]
fn btoa_refuses_a_unit_above_one_byte() {
    assert_eq!(btoa(&[0x100]), None);
    assert_eq!(btoa(&[0xd800]), None);
}
