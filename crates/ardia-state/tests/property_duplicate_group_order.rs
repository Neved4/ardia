mod common;

use ardia_state::actions::Action;
use common::{World, check_invariants};
use proptest::prelude::*;

fn urls(w: &World, ids: &[ardia_state::TabId]) -> Vec<String> {
    ids.iter().map(|id| w.state.tabs[id].url.clone()).collect()
}

fn check_nested_duplicate(len: usize, start: usize, span: usize) -> Result<(), TestCaseError> {
    let mut w = World::new();
    let win = w.open();
    let tabs: Vec<_> = (0..len)
        .map(|i| w.open_tab(&win, &format!("https://t{i}.com")))
        .collect();
    let parent = w
        .act(Action::GroupTabs {
            tabs: tabs.clone(),
            name: "Parent".into(),
            pinned: false,
        })
        .group
        .expect("parent");
    let child_tabs: Vec<_> = tabs[start..start + span].to_vec();
    let child = w
        .act(Action::CreateGroup {
            tabs: child_tabs.clone(),
            name: "Child".into(),
        })
        .group
        .expect("child");
    let copy = w
        .act(Action::DuplicateGroup {
            group: child.clone(),
        })
        .group
        .expect("copy id");
    check_invariants(&w.state);

    let copied = w
        .state
        .groups
        .get(&copy)
        .expect("copy stays in state.groups");
    prop_assert_eq!(copied.parent_id.as_ref(), Some(&parent));
    prop_assert_eq!(urls(&w, &copied.tab_ids), urls(&w, &child_tabs));

    let mut expected: Vec<String> = (0..len).map(|i| format!("https://t{i}.com")).collect();
    let block: Vec<String> = expected[start..start + span].to_vec();
    expected.splice(start + span..start + span, block);
    prop_assert_eq!(
        urls(&w, &w.state.groups[&parent].tab_ids),
        expected,
        "the copy must sit right after the child's last tab inside the parent"
    );
    Ok(())
}

proptest! {
    #![proptest_config(ProptestConfig { cases: 200, ..ProptestConfig::default() })]

    #[test]
    fn duplicating_a_nested_folder_keeps_its_parent_and_places_the_copy_after_it(
        len in 2usize..7,
        seed_start in 0usize..6,
        seed_span in 1usize..6,
    ) {
        let start = seed_start % (len - 1);
        let span = 1 + seed_span % (len - start);
        check_nested_duplicate(len, start, span)?;
    }
}

#[test]
fn duplicating_a_middle_child_of_a_parent_keeps_the_copy_inside_it() {
    check_nested_duplicate(6, 1, 2).unwrap();
}
