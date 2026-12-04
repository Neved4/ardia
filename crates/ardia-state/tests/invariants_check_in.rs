use ardia_state::model::Millis;
use ardia_state::ntp_extras::{CHECK_IN_AFTER_MS, check_in_due};
use proptest::prelude::*;

#[test]
fn check_in_fires_exactly_at_the_week_mark() {
    assert!(!check_in_due(Some(0), None, CHECK_IN_AFTER_MS - 1));
    assert!(check_in_due(Some(0), None, CHECK_IN_AFTER_MS));
    assert!(!check_in_due(None, None, Millis::MAX));
    assert!(!check_in_due(Some(0), Some(0), Millis::MAX));
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(4096))]

    #[test]
    fn due_iff_the_exact_elapsed_time_reaches_the_threshold(start in any::<i64>(), now in any::<i64>()) {
        let elapsed = i128::from(now) - i128::from(start);
        prop_assert_eq!(
            check_in_due(Some(start), None, now),
            elapsed >= i128::from(CHECK_IN_AFTER_MS)
        );
    }

    #[test]
    fn a_finished_check_in_is_never_due(start in any::<i64>(), done in any::<i64>(), now in any::<i64>()) {
        prop_assert!(!check_in_due(Some(start), Some(done), now));
    }

    #[test]
    fn once_due_it_stays_due_as_time_moves_on(start in any::<i64>(), x in any::<i64>(), y in any::<i64>()) {
        let (a, b) = (x.min(y), x.max(y));
        if check_in_due(Some(start), None, a) {
            prop_assert!(check_in_due(Some(start), None, b));
        }
    }
}
