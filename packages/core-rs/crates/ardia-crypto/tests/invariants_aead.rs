//! Invariants for AES-256-GCM through the RustCrypto backend: seal then open round-trips; a flipped
//! ciphertext byte, a wrong AAD or a wrong key is always refused; the in-place variants agree with
//! the one-shot ones. Seeded inputs, not a proof.
use ardia_crypto::{Crypto, CryptoError, RustCrypto};

fn bytes(seed: u64, n: usize) -> Vec<u8> {
    let mut s = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
    (0..n)
        .map(|_| {
            s = s.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            (s >> 33) as u8
        })
        .collect()
}

#[test]
fn seal_then_open_round_trips_for_many_lengths_and_inputs() {
    for seed in 1..=60u64 {
        let key: [u8; 32] = bytes(seed, 32).try_into().unwrap();
        let nonce: [u8; 12] = bytes(seed + 1000, 12).try_into().unwrap();
        let aad = bytes(seed + 2000, (seed % 17) as usize);
        let plain = bytes(seed + 3000, (seed * 7 % 300) as usize);
        let sealed = RustCrypto::aes256gcm_seal(&key, &nonce, &aad, &plain).unwrap();
        assert_eq!(sealed.len(), plain.len() + 16, "seed {seed}");
        let opened = RustCrypto::aes256gcm_open(&key, &nonce, &aad, &sealed).unwrap();
        assert_eq!(opened.as_slice(), plain.as_slice(), "seed {seed}");
    }
}

#[test]
fn a_flipped_ciphertext_or_tag_byte_is_refused() {
    let key = [7u8; 32];
    let nonce = [9u8; 12];
    let sealed = RustCrypto::aes256gcm_seal(&key, &nonce, b"aad", b"hello world").unwrap();
    for i in 0..sealed.len() {
        let mut bad = sealed.clone();
        bad[i] ^= 1;
        assert_eq!(
            RustCrypto::aes256gcm_open(&key, &nonce, b"aad", &bad).err(),
            Some(CryptoError::Authentication),
            "byte {i} flipped was accepted"
        );
    }
}

#[test]
fn a_wrong_aad_key_or_nonce_is_refused() {
    let key = [7u8; 32];
    let nonce = [9u8; 12];
    let sealed = RustCrypto::aes256gcm_seal(&key, &nonce, b"aad", b"payload").unwrap();
    assert!(RustCrypto::aes256gcm_open(&key, &nonce, b"other", &sealed).is_err());
    assert!(RustCrypto::aes256gcm_open(&[8u8; 32], &nonce, b"aad", &sealed).is_err());
    assert!(RustCrypto::aes256gcm_open(&key, &[10u8; 12], b"aad", &sealed).is_err());
}

#[test]
fn the_in_place_seal_matches_the_one_shot_seal() {
    for seed in 1..=40u64 {
        let key: [u8; 32] = bytes(seed, 32).try_into().unwrap();
        let nonce: [u8; 12] = bytes(seed + 500, 12).try_into().unwrap();
        let aad = bytes(seed + 900, 5);
        let plain = bytes(seed + 700, (seed * 3 % 90) as usize);
        let one_shot = RustCrypto::aes256gcm_seal(&key, &nonce, &aad, &plain).unwrap();
        let mut buf = vec![0xEEu8; 4];
        buf.extend_from_slice(&plain);
        RustCrypto::aes256gcm_seal_in_place(&key, &nonce, &aad, &mut buf, 4).unwrap();
        assert_eq!(&buf[..4], &[0xEE; 4], "prefix changed, seed {seed}");
        assert_eq!(&buf[4..], one_shot.as_slice(), "seed {seed}");
    }
}

#[test]
fn the_in_place_open_matches_the_one_shot_open() {
    for seed in 1..=40u64 {
        let key: [u8; 32] = bytes(seed, 32).try_into().unwrap();
        let nonce: [u8; 12] = bytes(seed + 500, 12).try_into().unwrap();
        let plain = bytes(seed + 700, (seed * 5 % 120) as usize);
        let sealed = RustCrypto::aes256gcm_seal(&key, &nonce, b"x", &plain).unwrap();
        let mut buf = sealed.clone();
        RustCrypto::aes256gcm_open_in_place(&key, &nonce, b"x", &mut buf).unwrap();
        assert_eq!(buf, plain, "seed {seed}");
    }
}
