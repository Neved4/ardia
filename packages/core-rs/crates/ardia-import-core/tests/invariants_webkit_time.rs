//! Invariants for the Chromium (WebKit) timestamp conversion: a timestamp before the Unix epoch is
//! refused; a known instant converts to the exact Unix milliseconds; a non-numeric string is refused.
//! Exhaustive over a small grid of offsets. Not a proof over all i64.
use ardia_import_core::from_webkit;

// Microseconds between the WebKit epoch (1601-01-01) and the Unix epoch (1970-01-01).
const OFFSET_MICROS: i64 = 11_644_473_600_000_000;

#[test]
fn a_timestamp_at_or_before_the_unix_epoch_is_refused() {
    for micros in [0i64, 1, OFFSET_MICROS - 1, OFFSET_MICROS] {
        assert_eq!(from_webkit(&micros.to_string()), None, "micros {micros}");
    }
}

#[test]
fn a_known_instant_converts_to_the_exact_unix_milliseconds() {
    // One second after the Unix epoch in WebKit time is 1000 ms.
    let one_second_after = OFFSET_MICROS + 1_000_000;
    assert_eq!(from_webkit(&one_second_after.to_string()), Some(1000.0));
    let one_day_after = OFFSET_MICROS + 86_400_000_000;
    assert_eq!(from_webkit(&one_day_after.to_string()), Some(86_400_000.0));
}

#[test]
fn a_timestamp_after_the_epoch_is_never_negative() {
    for k in 1..=500i64 {
        let micros = OFFSET_MICROS + k * 7_919;
        let ms = from_webkit(&micros.to_string()).expect("after the epoch");
        assert!(ms > 0.0, "micros {micros} gave {ms}");
    }
}

#[test]
fn a_non_numeric_timestamp_is_refused() {
    for text in ["", "abc", "1.5", "+12", " 12 ", "1e9"] {
        assert_eq!(from_webkit(text), None, "{text:?}");
    }
}
