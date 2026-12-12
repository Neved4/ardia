use crate::msg::Msg;
use crate::settings::{SettingsWindowView, panes};
use ardia_state::{Action, ProfilePatch};

pub const SUGGEST: crate::settings::rows::Options = &[
    ("searchSuggestions", "Searches"),
    ("commandBarHistory", "Pages from history"),
    ("suggestOpenTabs", "Suggest open tabs"),
];

pub(crate) fn checklist_item(view: &SettingsWindowView, key: &'static str) -> (bool, Msg) {
    if key != "suggestOpenTabs" {
        let on = panes::bool_value(&view.state.settings, key);
        return (on, panes::set(key, !on));
    }
    let profile = panes::selected_profile(view).unwrap_or_else(|| panes::default_profile(view));
    let on = view
        .state
        .profiles
        .get(&profile)
        .is_none_or(|profile| profile.suggests_open_tabs());
    (
        on,
        Msg::Store(Action::UpdateProfile {
            profile,
            patch: ProfilePatch {
                suggest_open_tabs: Some(!on),
                ..ProfilePatch::default()
            },
        }),
    )
}
