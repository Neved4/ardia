//! Invariants for the telemetry sanitiser, endpoint gate and consent epoch.
//! Property tests (proptest), not proofs.
use ardia_telemetry::consent::Consent;
use ardia_telemetry::sanitize::{clean_properties, scrub_text, valid_key};
use ardia_telemetry::test_endpoint;
use proptest::prelude::*;
use serde_json::{Map, Value, json};

proptest! {
    #![proptest_config(ProptestConfig::with_cases(2000))]

    #[test]
    fn scrubbed_text_fits_the_cap(input in ".{0,300}", max in 1usize..=200) {
        let out = scrub_text(&input, max);
        prop_assert!(out.chars().count() <= max, "{input:?} -> {out:?} exceeds {max}");
    }

    #[test]
    fn scrubbed_text_is_one_line_without_control_characters(input in ".{0,300}") {
        let out = scrub_text(&input, 64);
        prop_assert!(!out.chars().any(|c| c.is_control()), "{out:?}");
    }

    #[test]
    fn cleaned_properties_keep_only_valid_keys_and_scalar_values(
        key in "[a-zA-Z0-9_. -]{0,12}",
        text in ".{0,80}",
        number in any::<f64>(),
    ) {
        let mut props = Map::new();
        props.insert(key.clone(), json!(text));
        props.insert("nested".into(), json!({"a": 1}));
        props.insert("list".into(), json!([1, 2]));
        props.insert("num".into(), json!(number));
        let out = clean_properties(&props);
        for (k, v) in &out {
            prop_assert!(valid_key(k), "kept invalid key {k:?}");
            prop_assert!(!matches!(v, Value::Array(_) | Value::Object(_)), "kept {k:?} = {v}");
        }
        prop_assert!(!out.contains_key("nested"));
        prop_assert!(!out.contains_key("list"));
    }

    #[test]
    fn only_loopback_http_endpoints_are_accepted(value in ".{0,80}") {
        if let Some(accepted) = test_endpoint(true, Some(&value)) {
            let trimmed = value.trim();
            prop_assert!(
                trimmed.starts_with("http://127.0.0.1") || trimmed.starts_with("http://localhost"),
                "accepted {value:?}"
            );
            prop_assert_eq!(accepted, trimmed.to_owned());
        }
    }

    #[test]
    fn a_consent_epoch_round_trips(epoch in "[a-z0-9-]{1,24}") {
        let consent = Consent::from_epoch(&epoch).expect("non-empty epoch");
        prop_assert_eq!(consent.epoch(), epoch.as_str());
    }
}

#[test]
fn an_empty_consent_epoch_is_no_consent() {
    assert!(Consent::from_epoch("").is_none());
}

#[test]
fn an_endpoint_outside_the_isolated_loopback_is_refused() {
    assert_eq!(test_endpoint(false, Some("http://127.0.0.1:9")), None);
    assert_eq!(test_endpoint(true, Some("https://127.0.0.1:9")), None);
    assert_eq!(test_endpoint(true, Some("http://localhost@evil.example")), None);
}
