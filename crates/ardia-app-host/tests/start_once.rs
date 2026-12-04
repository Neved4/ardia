//! The exported start and stop entry points, called the way an engine calls them. The start state
//! (`STARTED`) lives for the whole process, so each test file is its own process.
//!
//! Only compiled where the hosted start refuses (macOS): Linux and Windows engines pass a real function
//! table, which these checks do not build.
#![cfg(not(any(target_os = "linux", target_os = "windows")))]

use std::ffi::CStr;
use std::ptr;

use ardia_app_host::{
    ArdiaAppStart, ArdiaAppStartFailureText, ArdiaAppStop, START_AGAIN, START_REFUSED,
};

#[test]
fn the_start_runs_once_and_a_text_handed_out_earlier_stays_valid() {
    unsafe {
        // Stopping before any start is a no-op.
        ArdiaAppStop();
        // On macOS the hosted start refuses before it reads the engine table, so a null table is safe here.
        assert_eq!(ArdiaAppStart(ptr::null()), START_REFUSED);
        let first = ArdiaAppStartFailureText();
        let first_text = CStr::from_ptr(first).to_str().expect("utf-8").to_owned();
        assert!(first_text.contains("macOS starts from the ardia binary"));

        assert_eq!(ArdiaAppStart(ptr::null()), START_AGAIN);
        ArdiaAppStop();
        ArdiaAppStop();

        // The pointer handed out before the second start still reads the first refusal: the text is leaked
        // on purpose, so it never dangles.
        assert_eq!(CStr::from_ptr(first).to_str().expect("utf-8"), first_text);
    }
}
