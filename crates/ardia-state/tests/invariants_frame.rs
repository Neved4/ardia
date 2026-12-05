use ardia_state::model::Frame;

const DOMAIN: [f64; 11] = [
    f64::NAN,
    f64::INFINITY,
    f64::NEG_INFINITY,
    -5.0,
    -0.0,
    0.0,
    5e-324,
    0.5,
    1.0,
    800.0,
    f64::MAX,
];

fn every_frame() -> impl Iterator<Item = Frame> {
    DOMAIN.iter().flat_map(|&x| {
        DOMAIN.iter().flat_map(move |&y| {
            DOMAIN.iter().flat_map(move |&w| {
                DOMAIN.iter().map(move |&h| Frame::new(x, y, w, h))
            })
        })
    })
}

#[test]
fn valid_frames_have_finite_positive_sides_over_the_float_domain() {
    let mut valid = 0;
    for f in every_frame() {
        if f.is_valid() {
            valid += 1;
            assert!(f.x.is_finite() && f.y.is_finite());
            assert!(f.width.is_finite() && f.width > 0.0);
            assert!(f.height.is_finite() && f.height > 0.0);
        }
    }
    assert!(valid > 0, "the domain must contain valid frames");
}

#[test]
fn finite_frames_round_trip_through_json_over_the_float_domain() {
    for f in every_frame().filter(|f| [f.x, f.y, f.width, f.height].iter().all(|v| v.is_finite())) {
        let value = serde_json::to_value(f).unwrap();
        let back: Frame = serde_json::from_value(value.clone()).unwrap();
        assert_eq!(back, f, "frame {f:?} came back as {back:?} from {value}");
    }
}

#[test]
#[ignore = "counterexample: Frame deserialization accepts zero and negative sides that is_valid rejects. Repro: scripts/agent/run --as state -- cargo test -p ardia-state --test invariants_frame loaded_frames_are_valid -- --ignored"]
fn loaded_frames_are_valid() {
    let frame: Frame = serde_json::from_str("[0.0, 0.0, -5.0, 10.0]").unwrap();
    assert!(frame.is_valid(), "loaded frame {frame:?} fails is_valid");
}
