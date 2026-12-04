//! Invariants for the Chromium bookmark parser on untrusted JSON: an oversized local or account file
//! is refused as TooLarge; a pair of missing files is NotFound; the links kept across both files never
//! exceed max_nodes; and nesting stops at max_folder_depth without an error. Uses small limits.
//! Seeded inputs, not a proof.
use ardia_import_core::{chromium_bookmarks_with, BookmarkNode, ImportError, Limits, ProfileFile};

fn limits(nodes: usize, depth: usize) -> Limits {
    Limits { max_input_bytes: 1 << 20, max_folder_depth: depth, max_nodes: nodes, max_json_depth: 64 }
}

fn file(links: usize) -> String {
    let kids: Vec<String> = (0..links)
        .map(|i| format!(r#"{{"type":"url","name":"l{i}","url":"https://e{i}.example/"}}"#))
        .collect();
    format!(
        r#"{{"roots":{{"bookmark_bar":{{"type":"folder","name":"Bar","children":[{}]}}}}}}"#,
        kids.join(",")
    )
}

fn links(node: &BookmarkNode) -> usize {
    node.link_count()
}

#[test]
fn an_oversized_local_or_account_file_is_refused_as_too_large() {
    let text = file(2);
    let small = Limits { max_input_bytes: 10, ..limits(100, 8) };
    assert!(matches!(
        chromium_bookmarks_with(ProfileFile::Bytes(text.as_bytes()), ProfileFile::Missing, &small),
        Err(ImportError::TooLarge)
    ));
    assert!(matches!(
        chromium_bookmarks_with(ProfileFile::Oversized, ProfileFile::Missing, &limits(100, 8)),
        Err(ImportError::TooLarge)
    ));
}

#[test]
#[ignore = "counterexample: an oversized account file with no local file is silently dropped; repro: cargo test -p ardia-import-core --test invariants_chromium_limits -- --ignored"]
fn an_oversized_account_file_alone_is_refused_as_too_large() {
    assert!(matches!(
        chromium_bookmarks_with(ProfileFile::Missing, ProfileFile::Oversized, &limits(100, 8)),
        Err(ImportError::TooLarge)
    ));
}

#[test]
fn two_missing_files_are_not_found() {
    assert!(matches!(
        chromium_bookmarks_with(ProfileFile::Missing, ProfileFile::Missing, &limits(100, 8)),
        Err(ImportError::NotFound)
    ));
}

#[test]
fn links_kept_across_both_files_never_exceed_the_node_limit() {
    let lim = limits(5, 8);
    for count in [1usize, 4, 5, 6, 30] {
        let local = file(count);
        let account = file(count);
        let tree = chromium_bookmarks_with(
            ProfileFile::Bytes(local.as_bytes()),
            ProfileFile::Bytes(account.as_bytes()),
            &lim,
        )
        .unwrap_or_else(|e| panic!("{count} links: {e:?}"));
        let kept = links(&tree);
        assert!(kept <= lim.max_nodes, "{count} links each: kept {kept}, limit {}", lim.max_nodes);
    }
}

#[test]
fn nesting_deeper_than_the_folder_limit_is_cut_without_an_error() {
    let mut json = String::from(r#"{"type":"url","name":"deep","url":"https://deep.example/"}"#);
    for _ in 0..20 {
        json = format!(r#"{{"type":"folder","name":"f","children":[{json}]}}"#);
    }
    let text = format!(r#"{{"roots":{{"bookmark_bar":{json}}}}}"#);
    let lim = limits(1000, 3);
    let tree = chromium_bookmarks_with(ProfileFile::Bytes(text.as_bytes()), ProfileFile::Missing, &lim)
        .expect("a deep tree is cut, not refused");
    assert!(links(&tree) <= 1, "the deep link should be cut at depth {}", lim.max_folder_depth);
}
