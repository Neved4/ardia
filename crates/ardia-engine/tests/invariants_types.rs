//! Invariants for engine id and discriminant conversions in ardia_engine::types.
//! Exhaustive over the finite domains noted; not a proof over all u64.
use ardia_engine::{Adoption, EngineProfileId, EngineTabId, EngineWindowId, ViewToken};

#[test]
fn zero_is_refused_for_every_engine_id_and_view_token() {
    assert!(EngineWindowId::from_raw(0).is_none());
    assert!(EngineTabId::from_raw(0).is_none());
    assert!(EngineProfileId::from_raw(0).is_none());
    assert!(ViewToken::from_raw(0).is_none());
}

#[test]
fn every_nonzero_engine_id_round_trips_and_displays_with_its_prefix() {
    for raw in [1u64, 2, 42, 1 << 32, u64::MAX] {
        let window = EngineWindowId::from_raw(raw).expect("non-zero");
        assert_eq!(window.get(), raw);
        assert_eq!(window.to_string(), format!("window-{raw}"));
        assert_eq!(EngineTabId::from_raw(raw).unwrap().to_string(), format!("tab-{raw}"));
        assert_eq!(EngineProfileId::from_raw(raw).unwrap().to_string(), format!("profile-{raw}"));
        assert_eq!(ViewToken::from_raw(raw).unwrap().get(), raw);
    }
}

#[test]
fn raw_or_zero_is_zero_only_for_none() {
    assert_eq!(EngineWindowId::raw_or_zero(None), 0);
    assert_eq!(EngineWindowId::raw_or_zero(EngineWindowId::from_raw(9)), 9);
}

#[test]
fn adoption_maps_1_to_adopted_2_to_busy_and_everything_else_to_refused() {
    assert!(matches!(Adoption::from_raw(1), Adoption::Adopted));
    assert!(matches!(Adoption::from_raw(2), Adoption::Busy));
    for raw in -1000i64..=1000 {
        if raw == 1 || raw == 2 {
            continue;
        }
        assert!(matches!(Adoption::from_raw(raw), Adoption::Refused), "raw {raw}");
    }
}
