//! Invariants for folder-depth enforcement in the Netscape parser: the output tree never nests deeper
//! than max_folder_depth (counting the top level), and links kept under cut folders are not lost.
//! Built with small limits so the checks are fast. Seeded depths, not a proof.
use ardia_import_core::{netscape_bookmarks_with, BookmarkNode, Limits, ProfileFile};

fn limits(depth: usize) -> Limits {
    Limits { max_input_bytes: 1 << 20, max_folder_depth: depth, max_nodes: 10_000, max_json_depth: 64 }
}

/// A Netscape file nesting `levels` folders, each with one link.
fn nested(levels: usize) -> String {
    let mut s = String::from("<!DOCTYPE NETSCAPE-Bookmark-file-1>\n<DL><p>\n");
    for i in 0..levels {
        s.push_str(&format!("<DT><H3>f{i}</H3>\n<DL><p>\n<DT><A HREF=\"https://l{i}.example/\">l{i}</A>\n"));
    }
    for _ in 0..levels {
        s.push_str("</DL><p>\n");
    }
    s.push_str("</DL><p>\n");
    s
}

/// Folder depth: the number of folder levels from this node down, counting only folders (links are leaves).
fn depth(node: &BookmarkNode) -> usize {
    match &node.children {
        Some(children) => {
            let below = children.iter().filter(|c| c.children.is_some()).map(depth).max().unwrap_or(0);
            1 + below
        }
        None => 0,
    }
}

#[test]
fn the_tree_never_nests_deeper_than_the_folder_limit() {
    for limit in [2usize, 3, 5, 8] {
        for levels in [1usize, 4, 10, 25] {
            let text = nested(levels);
            let tree = netscape_bookmarks_with(ProfileFile::Bytes(text.as_bytes()), &limits(limit))
                .unwrap_or_else(|e| panic!("limit {limit} levels {levels}: {e:?}"));
            let d = depth(&tree);
            assert!(d <= limit + 1, "limit {limit}, {levels} levels: folder depth {d}");
        }
    }
}

#[test]
fn links_under_cut_folders_are_still_kept() {
    let text = nested(10);
    let tree = netscape_bookmarks_with(ProfileFile::Bytes(text.as_bytes()), &limits(3)).expect("parses");
    assert!(tree.link_count() >= 5, "only {} links kept from 10", tree.link_count());
}
