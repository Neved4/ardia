//! Invariants for sealed passwords (SyncKeys::seal_password / open_password): a password round-trips
//! for its origin and username; a different origin or username is refused; sealing is deterministic
//! for the same inputs. Seeded inputs, not a proof.
use ardia_sync_core::{Error, SyncKeys};

const ENTROPY: [u8; 32] = [0x42; 32];

fn keys() -> SyncKeys {
    SyncKeys::new(&ENTROPY)
}

#[test]
fn a_password_round_trips_for_its_origin_and_username() {
    let k = keys();
    for (pw, origin, user) in [
        ("hunter2", "https://example.com", "alice"),
        ("", "https://a.test", ""),
        ("ünïcödé pässwörd ✓", "https://b.test", "bob@mail"),
        (&"x".repeat(300), "https://c.test", "carol"),
    ] {
        let sealed = k.seal_password(pw, origin, user).unwrap();
        let back = k.open_password(&sealed, origin, user).unwrap();
        assert_eq!(back.as_str(), pw);
    }
}

#[test]
fn a_different_origin_or_username_is_refused() {
    let k = keys();
    let sealed = k.seal_password("secret", "https://example.com", "alice").unwrap();
    assert_eq!(
        k.open_password(&sealed, "https://other.test", "alice").err(),
        Some(Error::Authentication)
    );
    assert_eq!(
        k.open_password(&sealed, "https://example.com", "mallory").err(),
        Some(Error::Authentication)
    );
}

#[test]
fn sealing_the_same_password_for_the_same_site_is_deterministic() {
    let k = keys();
    let a = k.seal_password("secret", "https://example.com", "alice").unwrap();
    let b = k.seal_password("secret", "https://example.com", "alice").unwrap();
    assert_eq!(a, b);
    let c = k.seal_password("secret!", "https://example.com", "alice").unwrap();
    assert_ne!(a, c, "different passwords must not seal to the same value");
}
