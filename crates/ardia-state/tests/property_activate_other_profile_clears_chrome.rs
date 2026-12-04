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

fn check_activate(
    home_tabs: usize,
    selected: &[bool],
    site_controls: bool,
    peek_open: bool,
) -> Result<(), TestCaseError> {
    let mut w = World::new();
    let win = w.open();
    let home = w.default_profile();
    let work = work_profile(&mut w);
    switch(&mut w, &win, &work);
    let other = w.open_tab(&win, "https://work.test/");
    switch(&mut w, &win, &home);
    let tabs: Vec<_> = (0..home_tabs)
        .map(|i| w.open_tab(&win, &format!("https://t{i}.test/")))
        .collect();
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
    w.act(Action::ActivateTab { tab: other });
    check_invariants(&w.state);

    prop_assert_eq!(&w.state.windows[&win].profile_id, &work);
    let chrome = &w.state.windows[&win].chrome;
    prop_assert!(
        chrome.selection.is_empty(),
        "the old profile's selection doesn't follow into the other profile"
    );
    prop_assert_eq!(chrome.selection_anchor.clone(), None);
    prop_assert_eq!(chrome.popover.clone(), None);
    prop_assert!(
        w.state.shown_peek(win.as_str()).is_none(),
        "the old profile's peek ends when another profile's tab is activated"
    );
    Ok(())
}

proptest! {
    #[test]
    fn activating_another_profiles_tab_clears_the_old_chrome(
        home_tabs in 1usize..5,
        selected in proptest::collection::vec(any::<bool>(), 4),
        site_controls in any::<bool>(),
        peek_open in any::<bool>(),
    ) {
        check_activate(home_tabs, &selected[..home_tabs], site_controls, peek_open)?;
    }
}

#[test]
fn pinned_activating_another_profiles_tab_drops_selection_popover_and_peek() {
    check_activate(2, &[true, true], true, true).expect("chrome must not survive activation");
}
