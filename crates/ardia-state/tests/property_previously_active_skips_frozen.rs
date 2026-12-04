mod common;

use std::sync::Arc;

use ardia_state::actions::Action;
use ardia_state::model::PageKind;
use ardia_state::settings::{AfterClosingTab, SettingsPatch};
use common::{World, check_invariants};
use proptest::prelude::*;

#[derive(Clone, Copy, Debug)]
enum Kind {
    Idle,
    Asleep,
    Frozen,
}

fn kind() -> impl Strategy<Value = Kind> {
    prop_oneof![Just(Kind::Idle), Just(Kind::Asleep), Just(Kind::Frozen)]
}

fn check_successor(kinds: &[Kind]) -> Result<(), TestCaseError> {
    let mut w = World::new();
    let win = w.open();
    w.act(Action::UpdateSettings {
        patch: SettingsPatch::new().set("afterClosingTab", AfterClosingTab::PreviouslyActive),
        from_sync: false,
    });
    // Tab 0 is an awake holder, so an awake successor always exists.
    let mut tabs = vec![w.open_tab(&win, "https://t0.test/")];
    for i in 0..kinds.len() {
        tabs.push(w.open_tab(&win, &format!("https://t{}.test/", i + 1)));
    }
    let closing = w.open_tab(&win, "https://closing.test/");
    tabs.push(closing.clone());
    for tab in &tabs {
        w.act(Action::ActivateTab { tab: tab.clone() });
    }
    let holder = tabs[0].clone();
    {
        let map = Arc::make_mut(&mut w.state.tabs);
        for (i, k) in kinds.iter().enumerate() {
            let id = tabs[i + 1].clone();
            let page = &mut Arc::make_mut(map.get_mut(&id).expect("tab")).page;
            page.kind = match k {
                Kind::Idle => PageKind::Idle,
                Kind::Asleep => PageKind::Asleep,
                Kind::Frozen => PageKind::Frozen {
                    holder: holder.clone(),
                },
            };
        }
    }
    let before = w.state.tabs.clone();
    w.close(&[&closing]);
    check_invariants(&w.state);

    let successor = w.active(&win);
    let chosen = before.get(&successor).expect("successor was open before the close");
    prop_assert!(
        !matches!(chosen.page.kind, PageKind::Asleep | PageKind::Frozen { .. }),
        "closing the active tab must hand focus to an awake tab, not a frozen or asleep one: {kinds:?}"
    );
    Ok(())
}

proptest! {
    #[test]
    fn previously_active_never_picks_a_frozen_or_asleep_tab(
        kinds in proptest::collection::vec(kind(), 1..6)
    ) {
        check_successor(&kinds)?;
    }
}

#[test]
fn pinned_frozen_tab_more_recent_than_the_awake_holder_is_not_the_successor() {
    check_successor(&[Kind::Frozen]).expect("frozen neighbour must be skipped");
}

