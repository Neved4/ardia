//! Invariants for the HTML tokenizer, reached through the public Netscape parser on hostile bytes:
//! parsing always returns (never panics or hangs) and returns either a tree or one of the defined
//! errors; unterminated comments and unclosed tags do not panic; and a link inside a comment is
//! never imported. Seeded inputs, not a proof of termination on all inputs.
use ardia_import_core::{netscape_bookmarks_with, ImportError, Limits, ProfileFile};

fn limits() -> Limits {
    Limits { max_input_bytes: 1 << 20, max_folder_depth: 16, max_nodes: 10_000, max_json_depth: 64 }
}

const ALPHABET: &[u8] = b"<>/=\"' aAhHdDlLbB!-&;#0123456789\n\x00\xff";

fn bytes(seed: u64, n: usize) -> Vec<u8> {
    let mut s = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
    (0..n)
        .map(|_| {
            s = s.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            // Bias toward markup characters so the tokenizer is exercised.
            ALPHABET[(s >> 40) as usize % ALPHABET.len()]
        })
        .collect()
}

#[test]
fn random_markup_never_panics_and_returns_a_defined_result() {
    for seed in 1..=400u64 {
        let input = bytes(seed, 1 + (seed as usize * 13) % 300);
        match netscape_bookmarks_with(ProfileFile::Bytes(&input), &limits()) {
            Ok(tree) => assert!(tree.link_count() <= limits().max_nodes, "seed {seed}"),
            Err(ImportError::Unreadable) => {}
            Err(other) => panic!("seed {seed}: unexpected {other:?}"),
        }
    }
}

#[test]
fn an_unterminated_comment_or_tag_does_not_panic() {
    for text in [
        "<!-- never closed",
        "<A HREF=\"https://x.example/\">open",
        "<DL><DT><A HREF=\"https://y.example/\">y</A><!--",
        "<",
        "<<<>>>",
    ] {
        let _ = netscape_bookmarks_with(ProfileFile::Bytes(text.as_bytes()), &limits());
    }
}

#[test]
fn a_link_inside_a_comment_is_never_imported() {
    let text = "<DL><p>\n<!-- <DT><A HREF=\"https://hidden.example/\">hidden</A> -->\n\
                <DT><A HREF=\"https://shown.example/\">shown</A>\n</DL><p>\n";
    let tree = netscape_bookmarks_with(ProfileFile::Bytes(text.as_bytes()), &limits()).expect("one link");
    let json = String::from_utf8(tree.to_json()).unwrap();
    assert!(json.contains("shown.example"), "{json}");
    assert!(!json.contains("hidden.example"), "a commented link was imported: {json}");
}
