use crate::window::browser_window::BrowserWindowView;

pub(super) fn active(view: &BrowserWindowView) {
    if !view.state.settings.reveal_keyboard_tab {
        return;
    }
    let Some(tab) = view.state.active_tab(view.window_id.as_str()) else {
        return;
    };
    let Some(target) = view.state.tab(tab.id.as_str()) else {
        return;
    };
    let key = format!("{}:{}", view.window_id, target.profile_id);
    let scroll = crate::sidebar::scroll_edge::handle(&key);
    crate::sidebar::selected_pill::reveal(&scroll, view.window_id.as_str(), &tab.id);
}
