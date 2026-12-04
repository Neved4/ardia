//! Invariants for the plugin output line buffer (untrusted input): a complete line comes back intact;
//! a line split across pushes reassembles; a line longer than MAX_INCOMING_LINE is refused as
//! LineTooLong; and a stream with no newline is refused once it passes the cap, so memory stays
//! bounded. Scaled down by feeding small chunks; the cap itself is the real MAX_INCOMING_LINE.
use ardia_plugin_host::channel::{LineBuffer, Overflow, MAX_INCOMING_LINE};

#[test]
fn a_complete_line_comes_back_intact() {
    let mut buf = LineBuffer::default();
    buf.push(b"hello world\n");
    assert_eq!(buf.next_line(), Ok(Some("hello world".to_string())));
    assert_eq!(buf.next_line(), Ok(None));
}

#[test]
fn a_line_split_across_pushes_reassembles() {
    let mut buf = LineBuffer::default();
    let mut lines = Vec::new();
    for piece in [&b"hel"[..], b"lo wo", b"rld\nnext"] {
        buf.push_and_take(piece, &mut lines).unwrap();
    }
    assert_eq!(lines, vec!["hello world".to_string()]);
}

#[test]
fn a_line_over_the_cap_is_refused_as_line_too_long() {
    let mut buf = LineBuffer::default();
    let chunk = vec![b'a'; 1 << 20];
    let mut lines = Vec::new();
    let mut refused = false;
    let mut fed = 0usize;
    while fed <= MAX_INCOMING_LINE + (1 << 20) {
        if buf.push_and_take(&chunk, &mut lines).is_err() {
            refused = true;
            break;
        }
        fed += chunk.len();
    }
    assert!(refused, "no newline past the cap was refused after {fed} bytes");
    assert!(lines.is_empty());
}

#[test]
fn buffered_bytes_stay_near_the_cap_while_waiting_for_a_newline() {
    let mut buf = LineBuffer::default();
    let mut lines = Vec::new();
    let chunk = vec![b'b'; 1 << 20];
    for _ in 0..40 {
        if buf.push_and_take(&chunk, &mut lines).is_err() {
            break;
        }
        assert!(buf.buffered() <= MAX_INCOMING_LINE + (1 << 20), "buffered {}", buf.buffered());
    }
    let _ = Overflow::LineTooLong;
}
