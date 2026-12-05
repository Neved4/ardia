//! Kani proofs for the version offer rules in `check_offer`.

use crate::{check_offer, Channel, Version};

/// The installed version is fixed so the proof covers every candidate against one baseline.
const INSTALLED: &str = "1.2.3";

/// Proof: on the Stable channel, `check_offer` never accepts a candidate that is not newer than
/// the installed version.
///
/// Bound: the candidate has the shape `d.d.d` (5 bytes). Each `d` is one ASCII digit, so the
/// symbolic space is 10^3 digit triples with fixed dots. Every such candidate parses, so the
/// harness does not pass vacuously. The installed version is fixed at `1.2.3`.
#[cfg(kani)]
mod check_offer_stable_5_bytes {
    use super::*;

    #[kani::proof]
    fn check_offer_stable_never_accepts_older_5_bytes() {
        let major: u8 = kani::any();
        let minor: u8 = kani::any();
        let patch: u8 = kani::any();
        kani::assume(major.is_ascii_digit());
        kani::assume(minor.is_ascii_digit());
        kani::assume(patch.is_ascii_digit());
        let bytes = [major, b'.', minor, b'.', patch];
        let candidate = core::str::from_utf8(&bytes).unwrap();

        if check_offer(candidate, INSTALLED, Channel::Stable).is_ok() {
            let offered = Version::parse(candidate).unwrap();
            let installed = Version::parse(INSTALLED).unwrap();
            assert!(offered > installed);
        }
    }
}
