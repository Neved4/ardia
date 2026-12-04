//! Invariant: `wipe` leaves every byte of the buffer zero, for every length we try, and an empty
//! buffer is left empty. Exhaustive over lengths 0..=512 with a non-zero fill.
use ardia_crypto::wipe;

#[test]
fn wipe_zeroes_every_byte_at_every_length_up_to_512() {
    for len in 0..=512usize {
        let mut buf = vec![0xA5u8; len];
        wipe(&mut buf);
        assert_eq!(buf.len(), len, "length changed at {len}");
        assert!(buf.iter().all(|&b| b == 0), "a byte survived at length {len}");
    }
}
