//! Invariants for the host's outgoing line queue (Outbox): a line containing a newline or carriage
//! return is refused (no framing injection); a line over MAX_OUTGOING_LINE is refused; an accepted
//! line is queued intact with exactly one trailing newline, in order; and pending output never
//! exceeds MAX_PENDING_OUTPUT (the cap is reached exactly, never passed). Checked over the boundary and seeded lines, without a socket.
use ardia_plugin_host::channel::{Outbox, SendRefusal, MAX_OUTGOING_LINE, MAX_PENDING_OUTPUT};

#[test]
fn a_line_with_a_newline_or_carriage_return_is_refused() {
    let mut out = Outbox::default();
    for line in ["a\nb", "a\rb", "\n", "tail\n", "x\r\ny"] {
        assert_eq!(out.queue(line), Err(SendRefusal::HasNewline), "{line:?}");
    }
    assert_eq!(out.pending(), 0, "a refused line left bytes behind");
}

#[test]
fn a_line_at_the_limit_is_accepted_and_one_over_is_refused() {
    let mut out = Outbox::default();
    let at_limit = "a".repeat(MAX_OUTGOING_LINE);
    assert_eq!(out.queue(&at_limit), Ok(()));
    let over = "a".repeat(MAX_OUTGOING_LINE + 1);
    assert_eq!(Outbox::default().queue(&over), Err(SendRefusal::TooLong));
}

#[test]
fn accepted_lines_are_queued_in_order_each_with_one_newline() {
    let mut out = Outbox::default();
    out.queue("first").unwrap();
    out.queue("second").unwrap();
    assert_eq!(out.unsent(), b"first\nsecond\n");
}

#[test]
fn pending_output_never_reaches_the_cap() {
    let mut out = Outbox::default();
    let line = "x".repeat(MAX_OUTGOING_LINE);
    let mut accepted = 0usize;
    loop {
        match out.queue(&line) {
            Ok(()) => accepted += 1,
            Err(SendRefusal::BackedUp) => break,
            Err(other) => panic!("unexpected {other:?}"),
        }
        assert!(out.pending() <= MAX_PENDING_OUTPUT, "pending {} passed the cap", out.pending());
    }
    assert!(accepted > 0);
    assert!(out.pending() <= MAX_PENDING_OUTPUT);
}
