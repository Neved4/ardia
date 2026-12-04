//! Invariants for the Netscape bookmark parser on untrusted input: an input over max_input_bytes is
//! refused with TooLarge before parsing; the number of links kept never exceeds max_nodes, however
//! many the file holds; and a file with no links is refused as Unreadable. Uses small limits so the
//! checks are fast. Seeded inputs, not a proof.
use ardia_import_core::{netscape_bookmarks_with, BookmarkNode, ImportError, Limits, ProfileFile};

fn small_limits() -> Limits {
    Limits {
        max_input_bytes: 4096,
        max_folder_depth: 4,
        max_nodes: 5,
        max_json_depth: 8,
    }
}

fn file_with_links(count: usize) -> String {
    let mut s = String::from("<!DOCTYPE NETSCAPE-Bookmark-file-1>\n<DL><p>\n");
    for i in 0..count {
        s.push_str(&format!("<DT><A HREF=\"https://e{i}.example/\">link {i}</A>\n"));
    }
    s.push_str("</DL><p>\n");
    s
}

fn count_links(node: &BookmarkNode) -> usize {
    node.link_count()
}

#[test]
fn an_input_over_the_byte_limit_is_refused_before_parsing() {
    let text = file_with_links(3);
    let limits = Limits { max_input_bytes: 10, ..small_limits() };
    assert!(matches!(
        netscape_bookmarks_with(ProfileFile::Bytes(text.as_bytes()), &limits),
        Err(ImportError::TooLarge)
    ));
}

#[test]
fn the_links_kept_never_exceed_the_node_limit() {
    let limits = Limits { max_input_bytes: 1 << 20, ..small_limits() };
    for count in [1usize, 4, 5, 6, 20, 100] {
        let text = file_with_links(count);
        match netscape_bookmarks_with(ProfileFile::Bytes(text.as_bytes()), &limits) {
            Ok(tree) => {
                let kept = count_links(&tree);
                assert!(kept <= limits.max_nodes, "{count} links in, {kept} kept, limit {}", limits.max_nodes);
            }
            Err(e) => panic!("{count} links: unexpected {e:?}"),
        }
    }
}

#[test]
fn a_file_with_no_links_is_refused_as_unreadable() {
    let text = "<!DOCTYPE NETSCAPE-Bookmark-file-1>\n<DL><p>\n</DL><p>\n";
    assert!(matches!(
        netscape_bookmarks_with(ProfileFile::Bytes(text.as_bytes()), &small_limits()),
        Err(ImportError::Unreadable)
    ));
}

#[test]
fn a_missing_or_oversized_file_is_refused_without_parsing() {
    assert!(matches!(
        netscape_bookmarks_with(ProfileFile::Missing, &small_limits()),
        Err(ImportError::NotFound)
    ));
    assert!(matches!(
        netscape_bookmarks_with(ProfileFile::Oversized, &small_limits()),
        Err(ImportError::TooLarge)
    ));
}
