use ardia_profile::{
    BUCKETS, FrameMetric, FrameSlot, Histogram, InputKind, Snapshot, Span, bucket_of, bucket_range,
    current_span, field_name, latency_band, mark_main_thread, span,
};

const EXHAUSTIVE_LIMIT: u64 = 1 << 20;

fn boundary_values() -> Vec<u64> {
    let mut values = vec![0, u64::MAX, u64::MAX - 1];
    for exp in 0..64u32 {
        let p = 1u64 << exp;
        for v in [
            p.wrapping_sub(1),
            p,
            p.wrapping_add(1),
            p.wrapping_mul(3) / 2,
        ] {
            values.push(v);
        }
    }
    values
}

fn lcg(seed: &mut u64) -> u64 {
    *seed = seed
        .wrapping_mul(6_364_136_223_846_793_005)
        .wrapping_add(1_442_695_040_888_963_407);
    *seed
}

#[test]
fn bucket_of_is_monotone_non_decreasing() {
    let mut previous = bucket_of(0);
    for us in 1..EXHAUSTIVE_LIMIT {
        let index = bucket_of(us);
        assert!(index >= previous, "bucket_of({us}) = {index} < {previous}");
        previous = index;
    }
    let mut sorted = boundary_values();
    sorted.sort_unstable();
    for pair in sorted.windows(2) {
        assert!(bucket_of(pair[0]) <= bucket_of(pair[1]), "{pair:?}");
    }
    assert!(bucket_of(u64::MAX) < BUCKETS);
}

#[test]
fn every_value_below_2_pow_36_lies_in_its_bucket_range() {
    let check = |us: u64| {
        let (low, high) = bucket_range(bucket_of(us));
        assert!(low <= us && us < high, "{us} not in {low}..{high}");
    };
    for us in 0..EXHAUSTIVE_LIMIT {
        check(us);
    }
    for v in boundary_values().into_iter().filter(|v| *v < 1 << 36) {
        check(v);
    }
    let mut seed = 7;
    for _ in 0..200_000 {
        check(lcg(&mut seed) % (1 << 36));
    }
}

#[test]
#[ignore = "counterexample: the top bucket (index BUCKETS-1) is clamped, so bucket_range gives 2^36 as its upper bound while bucket_of accepts any larger value. Repro: bucket_range(bucket_of(1 << 36)) is (2^36 - 2^33, 2^36), which excludes 2^36 itself."]
fn every_value_lies_in_its_bucket_range_counterexample() {
    let us = 1u64 << 36;
    let (low, high) = bucket_range(bucket_of(us));
    assert!(
        low <= us && us < high,
        "bucket_of({us}) = {} covers {low}..{high}",
        bucket_of(us)
    );
}

#[test]
fn bucket_range_is_the_inverse_partition() {
    for index in 0..BUCKETS {
        let (low, high) = bucket_range(index);
        assert!(low < high, "bucket {index}");
        if index + 1 < BUCKETS {
            assert_eq!(high, bucket_range(index + 1).0, "gap after bucket {index}");
        }
        assert_eq!(bucket_of(low), index, "bucket {index} low end");
    }
}

#[test]
fn percentile_is_monotone_and_bounded_by_max() {
    let mut seed = 11;
    for _ in 0..300 {
        let histogram = Histogram::new();
        let n = 1 + (lcg(&mut seed) % 64) as usize;
        for _ in 0..n {
            histogram.record_us(lcg(&mut seed) % (1 << 30));
        }
        let snapshot = histogram.snapshot();
        assert_eq!(snapshot.count, n as u64);
        assert_eq!(
            snapshot.buckets.iter().map(|b| u64::from(*b)).sum::<u64>(),
            snapshot.count
        );
        let mut previous = 0;
        for step in 0..=20 {
            let q = f64::from(step) / 20.0;
            let p = snapshot.percentile_us(q);
            assert!(p >= previous, "q={q}: {p} < {previous}");
            assert!(p <= snapshot.max_us, "q={q}: {p} > max {}", snapshot.max_us);
            previous = p;
        }
        assert_eq!(snapshot.percentile_us(1.0), snapshot.max_us);
    }
    assert_eq!(Snapshot::default().percentile_us(0.5), 0);
}

#[test]
#[ignore = "counterexample: sum_us is a wrapping u64 accumulator, so mean_us is wrong once the sum overflows. Repro: record_us(u64::MAX); record_us(2); snapshot().sum_us == 1 and mean_us() == 0 although the true mean is about 2^63."]
fn sum_matches_recorded_values_counterexample() {
    let histogram = Histogram::new();
    histogram.record_us(u64::MAX);
    histogram.record_us(2);
    let snapshot = histogram.snapshot();
    assert_eq!(snapshot.sum_us as u128, u64::MAX as u128 + 2);
}

#[test]
fn span_discriminants_index_their_tables() {
    for (index, span) in Span::ALL.iter().enumerate() {
        assert_eq!(*span as usize, index);
        assert_eq!(Span::from_index(index), Some(*span));
    }
    assert_eq!(Span::from_index(Span::ALL.len()), None);
    for (index, slot) in FrameSlot::ALL.iter().enumerate() {
        assert_eq!(*slot as usize, index);
    }
    for (index, metric) in FrameMetric::ALL.iter().enumerate() {
        assert_eq!(*metric as usize, index);
    }
    for (index, kind) in InputKind::ALL.iter().enumerate() {
        assert_eq!(*kind as usize, index);
    }
}

#[test]
fn span_count_leaves_sentinel_values_free() {
    const { assert!(Span::COUNT <= 254) };
}

#[test]
fn span_names_are_distinct_even_after_field_mapping() {
    let mut names = std::collections::HashSet::new();
    let mut fields = std::collections::HashSet::new();
    for span in Span::ALL {
        assert!(names.insert(span.name()), "duplicate name {}", span.name());
        assert!(
            fields.insert(field_name(span.name())),
            "field collision for {}",
            span.name()
        );
    }
}

#[test]
fn frame_trace_names_are_distinct() {
    let mut names = std::collections::HashSet::new();
    for slot in FrameSlot::ALL {
        for metric in FrameMetric::ALL {
            assert!(
                names.insert(slot.trace_name(*metric)),
                "{:?} {:?}",
                slot,
                metric
            );
        }
        for kind in InputKind::ALL {
            assert!(
                names.insert(slot.input_trace_name(*kind)),
                "{:?} {:?}",
                slot,
                kind
            );
        }
    }
}

#[test]
fn latency_band_matches_its_thresholds() {
    let thresholds = [16_667u64, 33_334, 50_000, 100_000];
    let mut previous = 0;
    for us in 0..120_000u64 {
        let band = latency_band(us);
        assert!(band >= previous);
        previous = band;
        let expected = thresholds.iter().filter(|t| us >= **t).count();
        assert_eq!(band, expected, "us={us}");
    }
}

#[test]
#[ignore = "counterexample: span guards are assumed to drop in LIFO order. Repro: mark_main_thread(); let a = span(Span::OmniboxQuery); let b = span(Span::FaviconDecode); drop(a); drop(b); current_span() is Some(OmniboxQuery) afterwards, not None."]
fn current_span_is_clear_after_all_guards_drop_counterexample() {
    mark_main_thread();
    let a = span(Span::OmniboxQuery);
    let b = span(Span::FaviconDecode);
    drop(a);
    drop(b);
    assert_eq!(current_span(), None);
}

#[test]
fn current_span_is_restored_in_lifo_order() {
    mark_main_thread();
    assert_eq!(current_span(), None);
    {
        let _outer = span(Span::OmniboxQuery);
        assert_eq!(current_span(), Some(Span::OmniboxQuery));
        {
            let _inner = span(Span::SessionSave);
            assert_eq!(current_span(), Some(Span::SessionSave));
        }
        assert_eq!(current_span(), Some(Span::OmniboxQuery));
    }
    assert_eq!(current_span(), None);
}
