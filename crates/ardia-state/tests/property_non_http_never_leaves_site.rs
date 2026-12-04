use ardia_state::omnibox::typed_redirects::leaves_the_site;
use proptest::prelude::*;

// A visit whose URL or target is not an http(s) page never counts as leaving
// a site, so no typed-redirect row is started or changed for it.
fn non_http_url() -> impl Strategy<Value = String> {
    (
        prop_oneof![Just("file://"), Just("file:///")],
        "[a-z0-9]{1,8}",
    )
        .prop_map(|(scheme, host)| format!("{scheme}{host}.test/x"))
}

fn http_url() -> impl Strategy<Value = String> {
    (prop_oneof![Just("http"), Just("https")], "[a-z]{1,8}")
        .prop_map(|(s, host)| format!("{s}://{host}.test/"))
}

proptest! {
    #[test]
    fn a_non_http_url_never_leaves_a_site(
        bad in non_http_url(),
        good in http_url(),
        bad_is_target in any::<bool>(),
    ) {
        let leaves = if bad_is_target {
            leaves_the_site(&good, &bad)
        } else {
            leaves_the_site(&bad, &good)
        };
        prop_assert!(!leaves, "non-http url {bad} must not count as leaving a site");
    }
}

#[test]
fn pinned_file_url_visit_does_not_leave_site() {
    assert!(!leaves_the_site("file:///tmp/page.html", "https://example.test/"));
}
