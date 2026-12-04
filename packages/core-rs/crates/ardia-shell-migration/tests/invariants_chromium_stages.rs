//! Invariants for the Chromium migration's stage names and exit codes. Stage names round-trip exactly
//! and nothing else parses. The exit code is 0 only for the four success outcomes, and a failure,
//! refusal and busy run each give a distinct non-zero code, so a caller never reads a failed migration
//! as a success. Exhaustive over the enum variants.
use ardia_shell_migration::{ChromiumReport, ChromiumStage, Outcome};

const ALL_STAGES: [ChromiumStage; 12] = [
    ChromiumStage::Layout,
    ChromiumStage::Lock,
    ChromiumStage::InUse,
    ChromiumStage::LocalState,
    ChromiumStage::Scan,
    ChromiumStage::Space,
    ChromiumStage::Staging,
    ChromiumStage::Backup,
    ChromiumStage::Swap,
    ChromiumStage::Progress,
    ChromiumStage::Report,
    ChromiumStage::Marker,
];

#[test]
fn every_stage_name_round_trips_and_no_other_name_parses() {
    for stage in ALL_STAGES {
        assert_eq!(ChromiumStage::parse(stage.as_str()), Some(stage), "{}", stage.as_str());
    }
    for text in ["", "Layout", "LAYOUT", "layout ", "in-use", "unknown", "marker\n"] {
        assert_eq!(ChromiumStage::parse(text), None, "{text:?} parsed as a stage");
    }
}

#[test]
fn stage_names_are_distinct() {
    let names: Vec<&str> = ALL_STAGES.iter().map(|s| s.as_str()).collect();
    let mut sorted = names.clone();
    sorted.sort_unstable();
    sorted.dedup();
    assert_eq!(sorted.len(), names.len(), "{names:?}");
}

fn report(outcome: Outcome) -> ChromiumReport {
    ChromiumReport {
        outcome,
        failed_stage: None,
        counts: Default::default(),
        duration_ms: 0,
        attempt: 1,
        prior_failed_stage: None,
        run: "run".into(),
    }
}

#[test]
fn only_the_four_success_outcomes_exit_zero() {
    for (outcome, code) in [
        (Outcome::Migrated, 0u8),
        (Outcome::MigratedWithSkips, 0),
        (Outcome::AlreadyMigrated, 0),
        (Outcome::NothingToMigrate, 0),
        (Outcome::Failed, 1),
        (Outcome::Refused, 2),
        (Outcome::Busy, 3),
    ] {
        assert_eq!(report(outcome).exit_code(), code, "{outcome:?}");
    }
}

#[test]
fn a_failure_never_exits_zero() {
    assert_ne!(report(Outcome::Failed).exit_code(), 0);
    assert_ne!(report(Outcome::Refused).exit_code(), 0);
    assert_ne!(report(Outcome::Busy).exit_code(), 0);
}
