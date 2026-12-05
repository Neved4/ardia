//! Bounded Kani proofs for the import core. Compiled only under `cfg(kani)`.
//! Every harness states its bound in its comment. Symbolic data is limited to
//! small byte or token arrays; larger cases use concrete inputs.

use crate::bookmark::{BookmarkNode, NodeType};
use crate::chromium_bookmarks::{chromium_bookmarks, chromium_bookmarks_with, Limits, ProfileFile};
use crate::error::ImportError;
use crate::html::Scanner;
use crate::json::nesting_within;
use crate::netscape_bookmarks::netscape_bookmarks_with;

fn limits(folder_depth: usize, json_depth: usize, input_bytes: usize) -> Limits {
    Limits {
        max_input_bytes: input_bytes,
        max_folder_depth: folder_depth,
        max_json_depth: json_depth,
        ..Limits::default()
    }
}

/// Number of folder levels below `node`, counting `node`'s direct children as level 1.
fn folder_levels(node: &BookmarkNode) -> usize {
    node.children
        .iter()
        .flatten()
        .filter(|child| child.node_type == NodeType::Folder)
        .map(|child| 1 + folder_levels(child))
        .max()
        .unwrap_or(0)
}

fn count_nodes(node: &BookmarkNode) -> usize {
    node.children.iter().flatten().map(|child| 1 + count_nodes(child)).sum()
}

// Bound: 6 bytes over the alphabet {'[', ']', 'a'}; max_depth in 0..=4.
// Proves nesting_within agrees with a reference peak-depth computation.
#[kani::proof]
#[kani::unwind(8)]
fn json_nesting_within_matches_reference_bounded() {
    const ALPHABET: [u8; 3] = [b'[', b']', b'a'];
    let mut bytes = [0u8; 6];
    for byte in bytes.iter_mut() {
        let index: usize = kani::any();
        kani::assume(index < ALPHABET.len());
        *byte = ALPHABET[index];
    }
    let max_depth: usize = kani::any();
    kani::assume(max_depth <= 4);

    let mut depth = 0usize;
    let mut peak = 0usize;
    for &byte in bytes.iter() {
        match byte {
            b'[' => {
                depth += 1;
                peak = peak.max(depth);
            }
            b']' => depth = depth.saturating_sub(1),
            _ => {}
        }
    }
    assert_eq!(nesting_within(&bytes, max_depth), peak <= max_depth);
}

// Bound: a 4-byte body over {'[', '{', '\\', 'a'} wrapped in quotes; max_depth 0.
// Proves brackets inside a JSON string never count toward nesting.
#[kani::proof]
#[kani::unwind(8)]
fn json_nesting_ignores_brackets_inside_strings() {
    const ALPHABET: [u8; 4] = [b'[', b'{', b'\\', b'a'];
    let mut text = [0u8; 6];
    text[0] = b'"';
    text[5] = b'"';
    for byte in text[1..5].iter_mut() {
        let index: usize = kani::any();
        kani::assume(index < ALPHABET.len());
        *byte = ALPHABET[index];
    }
    assert!(nesting_within(&text, 0));
}

// Bound: max_json_depth = 3; extra array nesting k in 0..=3 under "pad" gives JSON depth 2 + k.
// Proves the JSON depth cap accepts depth 3 and rejects depth 4 for chromium input.
#[kani::proof]
#[kani::unwind(8)]
fn chromium_json_depth_cap_boundary() {
    let limits = limits(64, 3, 1024);
    for k in 0..=3usize {
        let value = format!("{}0{}", "[".repeat(k), "]".repeat(k));
        let text = format!(
            "{{\"roots\":{{\"bookmark_bar\":{{\"type\":\"folder\",\"name\":\"b\"}},\"pad\":{value}}}}}"
        );
        let result = chromium_bookmarks_with(ProfileFile::Bytes(text.as_bytes()), ProfileFile::Missing, &limits);
        if 2 + k <= 3 {
            assert!(result.is_ok());
        } else {
            assert_eq!(result.err(), Some(ImportError::Unreadable));
        }
    }
}

// Bound: concrete inputs. Malformed local chromium JSON and wrong-shaped roots return Unreadable.
#[kani::proof]
#[kani::unwind(8)]
fn chromium_malformed_local_returns_unreadable() {
    let limits = Limits::default();
    for text in [&b"{"[..], b"[]", b"{\"roots\":[]}", b"not json", b"<<<<"] {
        let result = chromium_bookmarks_with(ProfileFile::Bytes(text), ProfileFile::Missing, &limits);
        assert_eq!(result.err(), Some(ImportError::Unreadable));
    }
}

// Bound: concrete. Documents the current behaviour: a malformed account-only file yields
// Ok(empty tree), not ImportError, because account errors are ignored. The issue's
// "malformed Chromium returns ImportError" claim is only true for the local file.
#[kani::proof]
#[kani::unwind(8)]
fn chromium_malformed_account_only_is_empty_ok() {
    let tree = chromium_bookmarks(ProfileFile::Missing, ProfileFile::Bytes(b"{")).unwrap();
    assert_eq!(count_nodes(&tree), 0);
}

// Bound: concrete. Absent input and size boundary are checked exactly at max_input_bytes.
#[kani::proof]
#[kani::unwind(8)]
fn chromium_absent_and_size_boundary() {
    let limits = limits(64, 200, 4);
    assert_eq!(
        chromium_bookmarks_with(ProfileFile::Missing, ProfileFile::Missing, &limits).err(),
        Some(ImportError::NotFound)
    );
    assert_eq!(
        chromium_bookmarks_with(ProfileFile::Bytes(b"<<<<"), ProfileFile::Missing, &limits).err(),
        Some(ImportError::Unreadable)
    );
    assert_eq!(
        chromium_bookmarks_with(ProfileFile::Bytes(b"<<<<<"), ProfileFile::Missing, &limits).err(),
        Some(ImportError::TooLarge)
    );
    assert_eq!(
        chromium_bookmarks_with(ProfileFile::Oversized, ProfileFile::Missing, &limits).err(),
        Some(ImportError::TooLarge)
    );
}

// Bound: n in 0..=3 nested folders, max_folder_depth = 2. Folder node n is always kept;
// its children (and the link) are parsed only when n < 2.
#[kani::proof]
#[kani::unwind(12)]
fn chromium_folder_depth_boundary() {
    let limits = limits(2, 200, 4096);
    for n in 0..=3usize {
        let link = "{\"type\":\"url\",\"name\":\"l\",\"url\":\"u\"}";
        let text = format!(
            "{{\"roots\":{{\"bookmark_bar\":{{\"type\":\"folder\",\"name\":\"b\",\"children\":[{}{}{}]}}}}}}",
            "{\"type\":\"folder\",\"name\":\"f\",\"children\":[".repeat(n),
            link,
            "]}".repeat(n),
        );
        let tree = chromium_bookmarks_with(ProfileFile::Bytes(text.as_bytes()), ProfileFile::Missing, &limits)
            .unwrap();
        let bar = &tree.children.as_ref().unwrap()[0];
        assert_eq!(folder_levels(bar), n);
        assert_eq!(bar.link_count(), if n < 2 { 1 } else { 0 });
    }
}

// Bound: n in 0..=3 nested headings, max_folder_depth = 2 (Netscape). Folders beyond the cap
// are flattened into the deepest kept folder, not rejected, so the link is never lost.
#[kani::proof]
#[kani::unwind(16)]
fn netscape_folder_depth_boundary() {
    let limits = limits(2, 200, 4096);
    for n in 0..=3usize {
        let text = format!(
            "<DL><p><DT><H3>root</H3><DL><p>{}<DT><A HREF=\"u\">t</A></DL>{}",
            "<DT><H3>f</H3><DL><p>".repeat(n),
            "</DL>".repeat(n + 1),
        );
        let tree = netscape_bookmarks_with(ProfileFile::Bytes(text.as_bytes()), &limits).unwrap();
        assert_eq!(tree.link_count(), 1);
        assert!(folder_levels(&tree) <= 2);
        assert_eq!(folder_levels(&tree), (1 + n).min(2));
    }
}

// Bound: concrete. Absent, oversized, and size-boundary Netscape inputs.
#[kani::proof]
#[kani::unwind(8)]
fn netscape_absent_and_size_boundary() {
    let limits = limits(64, 200, 4);
    assert_eq!(netscape_bookmarks_with(ProfileFile::Missing, &limits).err(), Some(ImportError::NotFound));
    assert_eq!(netscape_bookmarks_with(ProfileFile::Oversized, &limits).err(), Some(ImportError::TooLarge));
    assert_eq!(
        netscape_bookmarks_with(ProfileFile::Bytes(b"<<<<"), &limits).err(),
        Some(ImportError::Unreadable)
    );
    assert_eq!(
        netscape_bookmarks_with(ProfileFile::Bytes(b"<<<<<"), &limits).err(),
        Some(ImportError::TooLarge)
    );
}

// Bound: 2 tokens from a 14-token alphabet of Netscape fragments; max_folder_depth = 2,
// max_nodes = 6. Proves only Ok or Unreadable is returned, and the tree respects both caps.
#[kani::proof]
#[kani::unwind(6)]
fn netscape_token_sequences_only_unreadable_or_bounded_tree() {
    const TOKENS: [&str; 14] = [
        "<DL><p>",
        "<DT><H3>f</H3>",
        "<DL>",
        "</DL>",
        "<DT><A HREF=\"u\">t</A>",
        "<A HREF=\"place:x\">p</A>",
        "</H3>",
        "<!--",
        "-->",
        "&amp;",
        "<",
        "x",
        "<H3 PERSONAL_TOOLBAR_FOLDER=true>",
        "\"",
    ];
    let limits = Limits {
        max_folder_depth: 2,
        max_nodes: 6,
        ..Limits::default()
    };
    let mut text = String::new();
    for _ in 0..2 {
        let index: usize = kani::any();
        kani::assume(index < TOKENS.len());
        text.push_str(TOKENS[index]);
    }
    match netscape_bookmarks_with(ProfileFile::Bytes(text.as_bytes()), &limits) {
        Ok(tree) => {
            assert!(folder_levels(&tree) <= 2);
            assert!(count_nodes(&tree) <= 6);
        }
        Err(error) => assert_eq!(error, ImportError::Unreadable),
    }
}

// Bound: strings of 6 ASCII chars over {'<', '>', '!', '/', '-', 'a', ' ', '"'}.
// Fuel is 2*len+4 Scanner calls, so reaching `None` within it proves termination for this bound.
#[kani::proof]
#[kani::unwind(24)]
fn html_tokenizer_terminates_bounded() {
    const ALPHABET: [char; 8] = ['<', '>', '!', '/', '-', 'a', ' ', '"'];
    let mut text = String::new();
    for _ in 0..6 {
        let index: usize = kani::any();
        kani::assume(index < ALPHABET.len());
        text.push(ALPHABET[index]);
    }
    let fuel = 2 * text.len() + 4;
    let mut scanner = Scanner::new(&text);
    let mut finished = false;
    for step in 0..fuel {
        if step % 2 == 0 {
            if scanner.next_tag().is_none() {
                finished = true;
                break;
            }
        } else {
            scanner.text_until("a");
        }
    }
    assert!(finished || scanner.next_tag().is_none());
}
