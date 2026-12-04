//! Invariants for the 24-word recovery phrase: `entropy(phrase(e)) == e` for every entropy tried;
//! a phrase with a wrong word count is refused; and a phrase with one word replaced by a different
//! valid word is refused by the checksum for every position (no silent different key).
//! Seeded inputs, not a proof over all 2^256 entropies.
use ardia_sync_core::phrase::{entropy, phrase, words, ENTROPY_BYTES, WORD_COUNT};
use ardia_sync_core::PhraseError;

fn seeded(seed: u64) -> [u8; ENTROPY_BYTES] {
    let mut s = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
    let mut out = [0u8; ENTROPY_BYTES];
    for b in out.iter_mut() {
        s = s.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        *b = (s >> 33) as u8;
    }
    out
}

#[test]
fn phrase_then_entropy_round_trips_for_many_entropies() {
    for seed in 1..=500u64 {
        let e = seeded(seed);
        let text = phrase(&e);
        let back = entropy(&text).unwrap_or_else(|err| panic!("seed {seed}: {err:?}"));
        assert_eq!(back.as_ref(), &e, "seed {seed}");
    }
}

#[test]
fn a_phrase_with_the_wrong_word_count_is_refused() {
    let e = seeded(7);
    let text = phrase(&e);
    let short: String = text.split(' ').take(WORD_COUNT - 1).collect::<Vec<_>>().join(" ");
    assert!(matches!(entropy(&short), Err(PhraseError::WordCount(n)) if n == WORD_COUNT - 1));
}

#[test]
fn replacing_any_one_word_with_a_different_word_is_refused() {
    let e = seeded(11);
    let original = words(&e);
    let replacement = "abandon";
    for position in 0..WORD_COUNT {
        if original[position] == replacement {
            continue;
        }
        let mut edited: Vec<&str> = original.to_vec();
        edited[position] = replacement;
        let text = edited.join(" ");
        assert!(
            entropy(&text).is_err(),
            "position {position}: a one-word change was accepted as a valid phrase"
        );
    }
}
