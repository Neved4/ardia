mod common;

use ardia_state::actions::Action;
use ardia_state::model::TabPin;
use ardia_state::windows::WindowKind;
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

// A switch into a profile with no remembered tab, whose only tabs are parked
// pins, shows a new tab. It never focuses a parked pin.
fn check_switch(pins: &[bool]) -> Result<(), TestCaseError> {
    let mut w = World::new();
    let first = w.open();
    let work = work_profile(&mut w);
    switch(&mut w, &first, &work);
    let blank = w.active(&first);
    let mut pinned = Vec::new();
    for (i, is_tile) in pins.iter().enumerate() {
        let tab = w.open_tab(&first, &format!("https://p{i}.test/"));
        let pin = if *is_tile { TabPin::TILE } else { TabPin::Row };
        w.act(Action::SetPin {
            tab: tab.clone(),
            pin: Some(pin),
        });
        pinned.push(tab);
    }
    w.close(&[&blank]);
    let second = w
        .act(Action::OpenWindow {
            kind: WindowKind::Main,
            profile: Some(w.default_profile()),
            url: None,
            frame: None,
        })
        .window
        .expect("a window");
    w.act(Action::CloseWindow {
        window: first.clone(),
    });
    switch(&mut w, &second, &work);
    check_invariants(&w.state);

    let shown = &w.state.tabs[&w.active(&second)];
    prop_assert_eq!(&shown.profile_id, &work);
    prop_assert!(
        !shown.is_pinned(),
        "the switch shows a new tab, not a parked pin: {pins:?}"
    );
    prop_assert!(shown.url.is_empty());
    Ok(())
}

proptest! {
    #[test]
    fn switch_into_parked_pins_shows_a_new_tab(
        pins in proptest::collection::vec(any::<bool>(), 1..4),
    ) {
        check_switch(&pins)?;
    }
}

#[test]
fn pinned_two_parked_pins_do_not_take_focus_on_switch() {
    check_switch(&[true, false]).expect("a new tab, not the first pin");
}
