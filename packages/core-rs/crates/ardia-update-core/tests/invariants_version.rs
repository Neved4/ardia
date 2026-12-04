//! Invariants for update version ordering: `Version` ordering is total, antisymmetric and transitive
//! over a seeded set of versions, and `check_offer` never offers a candidate at or below the
//! installed version, and never offers a nightly on the stable channel. Seeded, not a proof.
use ardia_update_core::{check_offer, Channel, UpdateError, Version};

fn seeded_versions() -> Vec<String> {
    let mut out = Vec::new();
    let mut s: u64 = 99;
    let mut next = |n: u64| {
        s = s.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        (s >> 33) % n
    };
    for _ in 0..80 {
        let core = format!("{}.{}.{}", next(4), next(12), next(30));
        if next(2) == 0 {
            out.push(core);
        } else {
            out.push(format!("{core}-nightly.{}", next(20)));
        }
    }
    out
}

#[test]
fn version_order_is_total_antisymmetric_and_transitive() {
    let vs: Vec<Version> = seeded_versions().iter().map(|t| Version::parse(t).unwrap()).collect();
    for a in &vs {
        assert_eq!(a.cmp(a), std::cmp::Ordering::Equal);
        for b in &vs {
            assert_eq!(a.cmp(b), b.cmp(a).reverse(), "antisymmetry {a:?} {b:?}");
            for c in &vs {
                if a <= b && b <= c {
                    assert!(a <= c, "transitivity {a:?} {b:?} {c:?}");
                }
            }
        }
    }
}

#[test]
fn an_offer_is_never_at_or_below_the_installed_version() {
    let texts = seeded_versions();
    for candidate in &texts {
        for installed in &texts {
            for channel in [Channel::Stable, Channel::Nightly] {
                let offered = check_offer(candidate, installed, channel).is_ok();
                if offered {
                    let c = Version::parse(candidate).unwrap();
                    let i = Version::parse(installed).unwrap();
                    assert!(c > i, "offered {candidate} over {installed}");
                }
            }
        }
    }
}

#[test]
fn a_nightly_is_never_offered_on_the_stable_channel() {
    for candidate in seeded_versions().iter().filter(|t| t.contains("nightly")) {
        assert_eq!(
            check_offer(candidate, "0.0.0", Channel::Stable),
            Err(UpdateError::Channel),
            "{candidate}"
        );
    }
}
