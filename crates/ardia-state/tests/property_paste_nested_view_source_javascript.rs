use ardia_state::omnibox::{PasteAction, classify_paste};
use proptest::prelude::*;

// Prefixes that may sit between view-source: wrappers: spaces, tabs, and
// line breaks, which the paste path strips before it looks at the scheme.
fn filler() -> impl Strategy<Value = String> {
    proptest::collection::vec(prop_oneof![Just(' '), Just('\t'), Just('\n')], 0..3)
        .prop_map(|v| v.into_iter().collect())
}

fn check_paste(wraps: usize, gaps: &[String], javascript: &str) -> Result<(), TestCaseError> {
    let mut text = String::new();
    for i in 0..wraps {
        text.push_str(&gaps[i % gaps.len().max(1)]);
        text.push_str("view-source:");
    }
    text.push_str(javascript);
    if let Some(PasteAction::Go(url)) = classify_paste(&text) {
        let lower = url.to_ascii_lowercase();
        prop_assert!(
            !lower.starts_with("javascript:") && !lower.starts_with("view-source:"),
            "a pasted view-source: chain around javascript: must never navigate: {text:?} -> {url:?}"
        );
    }
    Ok(())
}

proptest! {
    #[test]
    fn nested_view_source_javascript_pastes_never_navigate(
        wraps in 1usize..5,
        gaps in proptest::collection::vec(filler(), 1..4),
        body in "[a-z0-9()]{0,12}",
    ) {
        check_paste(wraps, &gaps, &format!("javascript:{body}"))?;
    }
}

#[test]
fn pinned_nested_view_source_javascript_paste_searches() {
    let nested = "view-source:view-source:javascript:alert(1)";
    assert_eq!(
        classify_paste(nested),
        Some(PasteAction::Search(nested.into()))
    );
}
