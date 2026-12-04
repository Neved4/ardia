use std::sync::Arc;

use ardia_state::ProfileId;
use ardia_theme::ProfileColor;
use ardia_state::profiles::Profile;
use ardia_state::actions::Action;
use ardia_state::downloads::{Download, download_visible_in};
use ardia_state::ids::IdGen;
use ardia_state::windows::WindowKind;
use ardia_state::{BrowserState, BrowserStore};
use proptest::prelude::*;
use serde_json::json;

fn download(id: &str, profile: &str) -> Download {
    serde_json::from_value(json!({
        "id": id,
        "url": format!("https://dl.example/{id}"),
        "filename": id,
        "path": format!("/tmp/{id}"),
        "state": "finished",
        "received": 0,
        "total": 1,
        "profile": profile,
        "offTheRecord": null,
    }))
    .unwrap()
}

// A download whose profile folder names a profile, with or without a prefix
// the engine adds, shows in that profile's windows.
fn check_visible(name: &str, prefix: &str) -> Result<(), TestCaseError> {
    let mut state = BrowserState::default();
    let id = ProfileId::new(format!("{prefix}{name}"));
    Arc::make_mut(&mut state.profiles).insert(
        id.clone(),
        Arc::new(Profile::new(id.clone(), name, ProfileColor::Blue, 0)),
    );
    Arc::make_mut(&mut state.profile_order).push(id.clone());
    let store = BrowserStore::in_memory(state, IdGen::with_launch("prop-dl"));
    let window = store
        .dispatch(Action::OpenWindow {
            kind: WindowKind::Main,
            profile: Some(id.clone()),
            url: None,
            frame: None,
        })
        .unwrap()
        .window
        .expect("window");
    let folder = format!("/data/Chromium/{prefix}{name}");
    let item = download("dl-1", &folder);
    prop_assert!(
        download_visible_in(&store.snapshot(), &item, &window),
        "a download in profile folder {folder} shows in that profile's window"
    );
    Ok(())
}

proptest! {
    #[test]
    fn prefixed_profile_folder_downloads_show_in_their_window(
        name in "[A-Za-z][A-Za-z ]{0,8}",
        prefix in prop_oneof![Just(""), Just("Profile ")],
    ) {
        check_visible(&name, prefix)?;
    }
}

#[test]
fn pinned_prefixed_profile_data_id_still_shows_its_downloads() {
    check_visible("work", "Profile ").expect("prefixed profile still shows");
}
