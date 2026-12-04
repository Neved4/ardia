//! Invariants for the host's exit codes, which a supervisor reads: every code round-trips through
//! from_code, every other integer is refused, the numeric codes are distinct, and so are the reason
//! strings. Exhaustive over the exit codes and over 0..=255 for the refusal.
use ardia_plugin_host::exit::Exit;
use std::collections::HashSet;

const ALL: [Exit; 11] = [
    Exit::Normal,
    Exit::Usage,
    Exit::LoadFailed,
    Exit::OutOfMemory,
    Exit::CpuBudget,
    Exit::Stack,
    Exit::ChannelClosed,
    Exit::ChannelViolated,
    Exit::SandboxSetup,
    Exit::ShutdownDeadline,
    Exit::TurnWatchdog,
];

#[test]
fn every_exit_code_round_trips_and_no_other_small_integer_parses() {
    for exit in ALL {
        assert_eq!(Exit::from_code(exit.code()), Some(exit), "{exit:?}");
    }
    let known: HashSet<i32> = ALL.iter().map(|e| e.code()).collect();
    for code in -5..=255 {
        if !known.contains(&code) {
            assert_eq!(Exit::from_code(code), None, "code {code} parsed");
        }
    }
}

#[test]
fn exit_codes_and_reasons_are_each_distinct() {
    let codes: HashSet<i32> = ALL.iter().map(|e| e.code()).collect();
    let reasons: HashSet<&str> = ALL.iter().map(|e| e.reason()).collect();
    assert_eq!(codes.len(), ALL.len(), "two exits share a code");
    assert_eq!(reasons.len(), ALL.len(), "two exits share a reason");
}

#[test]
fn normal_exits_with_zero() {
    assert_eq!(Exit::Normal.code(), 0);
    assert_eq!(Exit::Normal.reason(), "normal");
}

#[test]
fn each_exit_keeps_its_documented_number() {
    // A supervisor reads these numbers, so they are pinned, not just self-consistent.
    let pinned = [
        (Exit::Normal, 0),
        (Exit::Usage, 64),
        (Exit::LoadFailed, 70),
        (Exit::OutOfMemory, 71),
        (Exit::CpuBudget, 72),
        (Exit::Stack, 73),
        (Exit::ChannelClosed, 74),
        (Exit::ChannelViolated, 75),
        (Exit::SandboxSetup, 76),
        (Exit::ShutdownDeadline, 77),
        (Exit::TurnWatchdog, 78),
    ];
    for (exit, code) in pinned {
        assert_eq!(exit.code(), code, "{exit:?}");
    }
}
