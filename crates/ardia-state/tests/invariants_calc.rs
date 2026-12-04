use ardia_state::omnibox::calc::{calculate, evaluate};
use proptest::prelude::*;

proptest! {
    #![proptest_config(ProptestConfig::with_cases(4000))]

    #[test]
    fn calculate_never_panics_on_arbitrary_text(input in ".{0,64}") {
        let _ = calculate(&input);
    }

    #[test]
    fn evaluate_never_panics_on_expression_shaped_text(input in "[0-9a-z+\\-*/^()., %!]{0,48}") {
        let _ = evaluate(&input);
    }

    #[test]
    fn evaluate_only_returns_finite_numbers(input in "[0-9+\\-*/^()., ]{0,48}") {
        if let Some(value) = evaluate(&input) {
            prop_assert!(value.is_finite(), "{input:?} evaluated to {value}");
        }
    }
}
