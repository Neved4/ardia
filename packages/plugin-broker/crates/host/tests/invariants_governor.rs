//! Invariants for the plugin governor's state, without timing: an exhausted heap reports OutOfMemory;
//! a stop request reports Normal; the first reason sticks (a later signal never overwrites an earlier
//! exhaustion); and arming a stop deadline is idempotent, so a second request never extends the grace.
//! Timing-free checks only; the CPU budgets are covered by the module's own tests.
use ardia_plugin_host::exit::Exit;
use ardia_plugin_host::governor::{Governor, Limits, TERMINATE};
use std::sync::atomic::Ordering;
use std::sync::Mutex;
use std::time::Duration;

/// TERMINATE is process-wide, so every test that touches it holds this lock to keep them from overlapping.
static GLOBAL: Mutex<()> = Mutex::new(());

fn governor() -> Governor {
    Governor::new(Limits::default())
}

#[test]
fn a_fresh_governor_reports_no_reason() {
    let _guard = GLOBAL.lock().unwrap_or_else(|e| e.into_inner());
    TERMINATE.store(false, Ordering::Relaxed);
    assert_eq!(governor().reason(), None);
}

#[test]
fn an_exhausted_heap_reports_out_of_memory() {
    let _guard = GLOBAL.lock().unwrap_or_else(|e| e.into_inner());
    TERMINATE.store(false, Ordering::Relaxed);
    let g = governor();
    g.heap.exhausted.set(true);
    assert_eq!(g.reason(), Some(Exit::OutOfMemory));
}

#[test]
fn the_first_reason_sticks_even_if_a_later_one_applies() {
    let _guard = GLOBAL.lock().unwrap_or_else(|e| e.into_inner());
    TERMINATE.store(false, Ordering::Relaxed);
    let g = governor();
    g.heap.exhausted.set(true);
    assert_eq!(g.reason(), Some(Exit::OutOfMemory));
    TERMINATE.store(true, Ordering::Relaxed);
    assert_eq!(g.reason(), Some(Exit::OutOfMemory), "a later stop overwrote the first reason");
    TERMINATE.store(false, Ordering::Relaxed);
}

#[test]
fn a_stop_request_reports_normal() {
    let _guard = GLOBAL.lock().unwrap_or_else(|e| e.into_inner());
    TERMINATE.store(true, Ordering::Relaxed);
    let g = governor();
    assert_eq!(g.reason(), Some(Exit::Normal));
    TERMINATE.store(false, Ordering::Relaxed);
}

#[test]
fn arming_the_stop_deadline_twice_does_not_extend_the_grace() {
    let g = Governor::new(Limits { stop_grace: Duration::from_millis(500), ..Limits::default() });
    assert!(!g.stopping());
    g.arm_stop_deadline();
    let first = g.stop_deadline_in().expect("armed");
    std::thread::sleep(Duration::from_millis(20));
    g.arm_stop_deadline();
    let second = g.stop_deadline_in().expect("still armed");
    assert!(second <= first, "second arm extended the deadline: {first:?} -> {second:?}");
    assert!(g.stopping());
}
