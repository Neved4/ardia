mod common;

use ardia_state::actions::Action;
use ardia_state::windows::Popover;
use ardia_state::{ProfileId, WindowId};
use common::{World, check_invariants};
use proptest::prelude::*;

fn work_profile(w: &mut World) -> ProfileId {
    w.act(Action::CreateProfile {
        name: "Work".into(),
        color: None,
        icon: None,
    })
    .profile
    .expect("a profile")
}

fn switch(w: &mut World, window: &WindowId, profile: &ProfileId) {
    w.act(Action::SwitchProfile {
        window: window.clone(),
        profile: profile.clone(),
    });
}

fn check_switch(
    tab_count: usize,
    selected: &[bool],
    site_controls: bool,
    peek_open: bool,
) -> Result<(), TestCaseError> {
    let mut w = World::new();
    let win = w.open();
    let tabs: Vec<_> = (0..tab_count)
        .map(|i| w.open_tab(&win, &format!("https://t{i}.test/")))
        .collect();
    let work = work_profile(&mut w);
    let picked: Vec<_> = tabs
        .iter()
        .zip(selected)
        .filter(|(_, on)| **on)
        .map(|(t, _)| t.clone())
        .collect();
    if !picked.is_empty() {
        w.act(Action::SelectTabs {
            window: win.clone(),
            tabs: picked,
        });
    }
    if site_controls {
        w.act(Action::SetPopover {
            window: win.clone(),
            popover: Some(Popover::SiteControls),
        });
    }
    if peek_open {
        w.act(Action::OpenPeek {
            window: win.clone(),
            url: "https://peek.test/".into(),
            source: None,
        });
    }
    switch(&mut w, &win, &work);
    check_invariants(&w.state);

    let chrome = &w.state.windows[&win].chrome;
    prop_assert!(
        chrome.selection.is_empty(),
        "a profile switch leaves none of the old profile's tabs selected"
    );
    prop_assert_eq!(chrome.selection_anchor.clone(), None);
    prop_assert_eq!(chrome.popover.clone(), None);
    prop_assert!(
        w.state.shown_peek(win.as_str()).is_none(),
        "a profile switch shows none of the old profile's peek"
    );
    Ok(())
}

proptest! {
    #[test]
    fn profile_switch_clears_selection_popover_and_peek(
        tab_count in 1usize..5,
        selected in proptest::collection::vec(any::<bool>(), 4),
        site_controls in any::<bool>(),
        peek_open in any::<bool>(),
    ) {
        check_switch(tab_count, &selected[..tab_count], site_controls, peek_open)?;
    }
}

#[test]
fn pinned_selection_popover_and_peek_from_the_old_profile_are_cleared() {
    check_switch(2, &[true, true], true, true).expect("chrome must not survive a switch");
}
