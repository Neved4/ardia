//! Invariants for sync key derivation and file ids: SyncKeys::new is deterministic for the same
//! entropy and different for different entropy; its chain tag and scope tags are stable across two
//! constructions; new_file_id yields distinct 26-character tags; and a file id is accepted as a tag.
//! Seeded entropies, not a proof over all inputs.
use ardia_sync_core::{is_tag, new_file_id, SyncKeys, TAG_LENGTH};

fn seeded(seed: u8) -> [u8; 32] {
    let mut out = [0u8; 32];
    for (i, b) in out.iter_mut().enumerate() {
        *b = seed.wrapping_mul(31).wrapping_add(i as u8).wrapping_mul(7);
    }
    out
}

#[test]
fn the_same_entropy_gives_the_same_chain_and_scope_tags() {
    for seed in 1..=20u8 {
        let a = SyncKeys::new(&seeded(seed));
        let b = SyncKeys::new(&seeded(seed));
        assert_eq!(a.chain_tag(), b.chain_tag(), "seed {seed}");
        assert_eq!(a.scope_tag("history"), b.scope_tag("history"), "seed {seed}");
    }
}

#[test]
fn different_entropy_gives_different_chain_tags() {
    let mut seen = std::collections::HashSet::new();
    for seed in 1..=60u8 {
        assert!(seen.insert(SyncKeys::new(&seeded(seed)).chain_tag().to_string()), "seed {seed} collided");
    }
}

#[test]
fn different_scopes_get_different_tags_under_one_key() {
    let k = SyncKeys::new(&seeded(3));
    let names = ["history", "bookmarks", "passwords", "settings", "local"];
    let tags: std::collections::HashSet<String> = names.iter().map(|n| k.scope_tag(n)).collect();
    assert_eq!(tags.len(), names.len());
}

#[test]
fn new_file_ids_are_distinct_tags_of_the_fixed_length() {
    let mut seen = std::collections::HashSet::new();
    for _ in 0..200 {
        let id = new_file_id().unwrap();
        assert_eq!(id.len(), TAG_LENGTH);
        assert!(is_tag(&id), "{id}");
        assert!(seen.insert(id.clone()), "a file id repeated: {id}");
    }
}
