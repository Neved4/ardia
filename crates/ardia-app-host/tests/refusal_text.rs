//! Counterexample. A second `ArdiaAppStart` is refused with START_AGAIN, and that refusal replaces the
//! failure text, so the text no longer names the reason the first start was refused.
//!
//! Reproduce (macOS, the only host where the hosted start refuses):
//!   cargo test -p ardia-app-host --test refusal_text -- --ignored
#![cfg(not(any(target_os = "linux", target_os = "windows")))]

use std::ffi::CStr;
use std::ptr;

use ardia_app_host::{ArdiaAppStart, ArdiaAppStartFailureText, START_AGAIN, START_REFUSED};

#[test]
#[ignore = "counterexample: a second start overwrites the first refusal text; repro: cargo test -p ardia-app-host --test refusal_text -- --ignored"]
fn a_second_start_keeps_the_first_refusal_text() {
    unsafe {
        assert_eq!(ArdiaAppStart(ptr::null()), START_REFUSED);
        let first = CStr::from_ptr(ArdiaAppStartFailureText())
            .to_str()
            .expect("utf-8")
            .to_owned();
        assert_eq!(ArdiaAppStart(ptr::null()), START_AGAIN);
        let after = CStr::from_ptr(ArdiaAppStartFailureText())
            .to_str()
            .expect("utf-8")
            .to_owned();
        assert_eq!(
            after, first,
            "the text after the second start no longer names the first refusal"
        );
    }
}
