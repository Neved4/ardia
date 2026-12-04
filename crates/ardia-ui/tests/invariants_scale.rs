//! Invariants for the interface-scale helpers in ardia_ui::scale. Property tests (not proofs).
use ardia_state::settings::{INTERFACE_SCALE_MAX, INTERFACE_SCALE_MIN};
use ardia_ui::scale::{sanitize, snap_to_device};
use proptest::prelude::*;

proptest! {
    #![proptest_config(ProptestConfig::with_cases(4000))]

    #[test]
    fn sanitized_scale_is_always_finite_and_in_range(value in any::<f64>()) {
        let out = sanitize(value);
        prop_assert!(out.is_finite());
        prop_assert!(f64::from(out) >= INTERFACE_SCALE_MIN - 1e-6);
        prop_assert!(f64::from(out) <= INTERFACE_SCALE_MAX + 1e-6);
    }

    #[test]
    fn sanitize_leaves_in_range_values_alone(value in INTERFACE_SCALE_MIN..=INTERFACE_SCALE_MAX) {
        prop_assert!((f64::from(sanitize(value)) - value).abs() <= 1e-6);
    }

    #[test]
    fn snap_returns_a_finite_value_near_the_input(points in -10_000.0f32..10_000.0, device in 0.5f32..4.0) {
        let out = snap_to_device(points, device);
        prop_assert!(out.is_finite());
        prop_assert!((out - points).abs() <= 1.0 / device + 1e-3, "{points} -> {out} on {device}");
    }
}

#[test]
fn a_non_finite_or_non_positive_device_leaves_points_unchanged() {
    for device in [0.0f32, -1.0, f32::NAN, f32::INFINITY] {
        assert_eq!(snap_to_device(3.7, device), 3.7, "device {device}");
    }
}

#[test]
fn a_non_finite_scale_falls_back_to_one() {
    assert_eq!(sanitize(f64::NAN), 1.0);
    assert_eq!(sanitize(f64::INFINITY), 1.0);
    assert_eq!(sanitize(f64::NEG_INFINITY), 1.0);
}
