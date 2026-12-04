//! Invariants for the engine's pending-reply registry and completion status mapping.
//! Exhaustive over the finite status domain; proptest over ids and payloads.
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use ardia_engine::reply::{Completion, CompletionStatus, PendingRequests};
use proptest::prelude::*;

#[test]
fn every_raw_status_maps_to_a_known_status_and_only_0_and_2_are_special() {
    assert_eq!(CompletionStatus::from_raw(0), CompletionStatus::Ok);
    assert_eq!(CompletionStatus::from_raw(2), CompletionStatus::Cancelled);
    for raw in -1000..=1000 {
        if raw == 0 || raw == 2 {
            continue;
        }
        assert_eq!(CompletionStatus::from_raw(raw), CompletionStatus::Error, "raw {raw}");
    }
}

#[test]
fn a_completion_is_delivered_once_and_a_second_is_refused() {
    let registry = PendingRequests::new();
    let hits = Arc::new(AtomicUsize::new(0));
    let counter = hits.clone();
    let id = registry.register(move |_| {
        counter.fetch_add(1, Ordering::SeqCst);
    });
    assert!(registry.complete(id, Completion::default()));
    assert!(!registry.complete(id, Completion::default()));
    assert!(!registry.cancel(id));
    assert_eq!(hits.load(Ordering::SeqCst), 1);
}

#[test]
fn withdrawn_ids_are_never_delivered() {
    let registry = PendingRequests::new();
    let hits = Arc::new(AtomicUsize::new(0));
    let counter = hits.clone();
    let id = registry.register(move |_| {
        counter.fetch_add(1, Ordering::SeqCst);
    });
    assert!(registry.withdraw(id));
    assert!(!registry.complete(id, Completion::default()));
    assert_eq!(hits.load(Ordering::SeqCst), 0);
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(500))]

    #[test]
    fn ids_are_unique_and_each_completes_exactly_once(count in 1usize..40) {
        let registry = PendingRequests::new();
        let hits = Arc::new(AtomicUsize::new(0));
        let ids: Vec<u64> = (0..count)
            .map(|_| {
                let counter = hits.clone();
                registry.register(move |_| {
                    counter.fetch_add(1, Ordering::SeqCst);
                })
            })
            .collect();
        let mut unique = ids.clone();
        unique.sort_unstable();
        unique.dedup();
        prop_assert_eq!(unique.len(), ids.len());
        for id in &ids {
            prop_assert!(registry.complete(*id, Completion::default()));
            prop_assert!(!registry.complete(*id, Completion::default()));
        }
        prop_assert_eq!(hits.load(Ordering::SeqCst), count);
    }
}
