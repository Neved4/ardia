use ardia_state::sync_engine::apply_batches::{ApplyBatch, Launch, finish_batch, start_applying};
use ardia_state::sync_engine::scope::ScopeState;
use proptest::prelude::*;

fn batch(id: i64, launch: &str, done: Option<f64>) -> ApplyBatch {
    serde_json::from_value(serde_json::json!({
        "id": id,
        "p": "p",
        "l": launch,
        "at": 0,
        "done": done,
        "k": {},
    }))
    .unwrap()
}

// Applying batches from an earlier launch that finished are dropped once their
// native save window has passed, so the list cannot grow without bound.
fn check_release(count: usize, elapsed_ms: f64) -> Result<(), TestCaseError> {
    let mut state = ScopeState::default();
    let list: Vec<_> = (0..count as i64)
        .map(|i| batch(i, "old", Some(0.0)))
        .collect();
    state.applying = Some(list);
    finish_batch(&mut state, Some(0), true, 0.0);
    start_applying(
        &mut state,
        1_000_000,
        Launch {
            id: "new",
            monotonic: elapsed_ms,
            native_save_ms: 100.0,
        },
    );
    let left = state.applying.as_ref().map_or(0, Vec::len);
    if elapsed_ms >= 100.0 {
        prop_assert_eq!(left, 0, "finished old batches are released after the save window");
    }
    prop_assert!(left <= count);
    Ok(())
}

proptest! {
    #[test]
    fn finished_old_batches_are_released_after_the_save_window(
        count in 1usize..40,
        elapsed in 0.0f64..500.0,
    ) {
        check_release(count, elapsed)?;
    }
}

#[test]
fn pinned_old_batch_finished_past_the_window_is_released() {
    check_release(3, 250.0).expect("released");
}
