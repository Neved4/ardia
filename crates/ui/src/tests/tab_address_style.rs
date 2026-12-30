use gpui::{Focusable, TestAppContext};
use state::model::TabPin;
use state::settings::SettingsPatch;
use state::{Action, TabId};

use super::support::{Browser, SteppedClock, tab_row_selector};
use crate::mock::HostCall;
use crate::sidebar::compact_address::Phase;

pub(super) fn open_with_style(cx: &mut TestAppContext, style: &str) -> Browser {
    let browser = Browser::open(cx);
    browser.act(
        cx,
        Action::UpdateSettings {
            patch: SettingsPatch::new().set("tabAddressStyle", style),
            from_sync: false,
        },
    );
    browser
}

pub(super) fn phase(browser: &Browser, cx: &mut TestAppContext) -> Option<Phase> {
    browser.view(cx, |view| {
        view.ui().compact_address.as_ref().map(|state| state.phase)
    })
}

pub(super) fn panel_open(browser: &Browser, cx: &mut TestAppContext) -> bool {
    browser.view(cx, |view| view.panel.is_open())
}

pub(super) fn rename_open(browser: &Browser, cx: &mut TestAppContext) -> bool {
    browser.view(cx, |view| view.ui().rename.is_some())
}

pub(super) fn page_press(browser: &Browser, cx: &mut TestAppContext) {
    browser.host.press_page(&browser.window);
    cx.run_until_parked();
}

#[gpui::test]
fn a_page_press_returns_the_full_compact_row_to_host(cx: &mut TestAppContext) {
    let browser = open_with_style(cx, "compact");
    let tab = browser.new_tab(cx, "https://www.example.com/docs/page");
    browser.redraw(cx);
    browser.click(cx, tab_row_selector(&tab));
    assert_eq!(phase(&browser, cx), Some(Phase::Full));

    page_press(&browser, cx);
    assert_eq!(phase(&browser, cx), None);
    assert!(!panel_open(&browser, cx));
}

#[gpui::test]
fn compact_active_row_shows_the_url_then_edits_inside_the_tab_pill(cx: &mut TestAppContext) {
    let browser = open_with_style(cx, "compact");
    let tab = browser.new_tab(cx, "https://www.example.com/docs/page");
    browser.redraw(cx);
    assert_eq!(browser.active(), tab);
    assert_eq!(phase(&browser, cx), None);

    browser.click(cx, tab_row_selector(&tab));
    assert_eq!(phase(&browser, cx), Some(Phase::Full));
    assert!(!panel_open(&browser, cx));

    browser.click(cx, tab_row_selector(&tab));
    assert_eq!(phase(&browser, cx), Some(Phase::InlineEdit));
    assert!(!rename_open(&browser, cx));
    assert!(!panel_open(&browser, cx));

    browser.keys(cx, "escape");
    assert_eq!(phase(&browser, cx), None);
    assert!(!field_focused(&browser, cx));
    assert!(!rename_open(&browser, cx));
    assert!(!panel_open(&browser, cx));
}

#[gpui::test]
fn a_press_outside_the_full_compact_row_returns_it_to_host(cx: &mut TestAppContext) {
    let browser = open_with_style(cx, "compact");
    let tab = browser.new_tab(cx, "https://www.example.com/docs/page");
    browser.redraw(cx);
    browser.click(cx, tab_row_selector(&tab));
    assert_eq!(phase(&browser, cx), Some(Phase::Full));

    browser.click(cx, "toolbar-back");
    assert_eq!(phase(&browser, cx), None);
    assert!(!panel_open(&browser, cx));
}

pub(super) fn open_top_strip_compact(cx: &mut TestAppContext) -> Browser {
    let browser = open_with_style(cx, "compact");
    browser.act(
        cx,
        Action::UpdateSettings {
            patch: SettingsPatch::new().set("tabLayout", "top"),
            from_sync: false,
        },
    );
    browser
}

pub(super) fn strip_tab_selector(tab: &TabId) -> &'static str {
    Box::leak(format!("strip-tab:{tab}").into_boxed_str())
}

fn strip_title_selector(tab: &TabId) -> &'static str {
    Box::leak(format!("strip-title:{tab}").into_boxed_str())
}

#[gpui::test]
fn compact_top_strip_chip_shows_the_url_then_edits_inside_the_tab_pill(cx: &mut TestAppContext) {
    let _clock = SteppedClock::start();
    let browser = open_top_strip_compact(cx);
    let tab = browser.new_tab(cx, "https://www.example.com/docs/page");
    browser.settle_strip(cx);
    assert_eq!(browser.active(), tab);
    assert!(browser.bounds(cx, strip_title_selector(&tab)).is_some());
    assert_eq!(phase(&browser, cx), None);

    browser.click(cx, strip_tab_selector(&tab));
    assert_eq!(phase(&browser, cx), Some(Phase::Full));
    assert!(!panel_open(&browser, cx));

    browser.click(cx, strip_tab_selector(&tab));
    assert_eq!(phase(&browser, cx), Some(Phase::InlineEdit));
    assert!(!rename_open(&browser, cx));
    assert!(!panel_open(&browser, cx));

    browser.keys(cx, "escape");
    assert_eq!(phase(&browser, cx), None);
    assert!(!field_focused(&browser, cx));
    assert!(!rename_open(&browser, cx));
    assert!(!panel_open(&browser, cx));

    for _ in 0..3 {
        browser.click(cx, strip_tab_selector(&tab));
        browser.settle_strip(cx);
    }
    assert!(rename_open(&browser, cx));
    assert_eq!(phase(&browser, cx), None);
}

#[gpui::test]
fn a_press_outside_the_full_compact_chip_returns_it_to_host(cx: &mut TestAppContext) {
    let _clock = SteppedClock::start();
    let browser = open_top_strip_compact(cx);
    let tab = browser.new_tab(cx, "https://www.example.com/docs/page");
    browser.settle_strip(cx);
    browser.click(cx, strip_tab_selector(&tab));
    assert_eq!(phase(&browser, cx), Some(Phase::Full));

    browser.click(cx, "toolbar-back");
    assert_eq!(phase(&browser, cx), None);
    assert!(!panel_open(&browser, cx));
}

#[gpui::test]
fn picking_another_tab_returns_the_compact_row_to_host(cx: &mut TestAppContext) {
    let browser = open_with_style(cx, "compact");
    let first = browser.new_tab(cx, "https://www.example.com/a");
    let second = browser.new_tab(cx, "https://news.example.org/b");
    browser.redraw(cx);
    browser.click(cx, tab_row_selector(&first));
    assert_eq!(phase(&browser, cx), None);
    browser.click(cx, tab_row_selector(&first));
    assert_eq!(phase(&browser, cx), Some(Phase::Full));

    browser.click(cx, tab_row_selector(&second));
    assert_eq!(browser.active(), second);
    assert_eq!(phase(&browser, cx), None);
}

#[gpui::test]
fn separate_style_never_enters_the_compact_states(cx: &mut TestAppContext) {
    let browser = open_with_style(cx, "separate");
    let tab = browser.new_tab(cx, "https://www.example.com/docs/page");
    browser.redraw(cx);
    browser.click(cx, tab_row_selector(&tab));
    browser.click(cx, tab_row_selector(&tab));
    assert_eq!(phase(&browser, cx), None);
    assert!(!panel_open(&browser, cx));
}

pub(super) fn set_setting(browser: &Browser, cx: &mut TestAppContext, key: &str, value: &str) {
    browser.act(
        cx,
        Action::UpdateSettings {
            patch: SettingsPatch::new().set(key, value),
            from_sync: false,
        },
    );
}

#[gpui::test]
fn compact_removes_the_toolbar_and_sidebar_address_fields(cx: &mut TestAppContext) {
    let browser = open_with_style(cx, "separate");
    browser.new_tab(cx, "https://www.example.com/docs/page");
    browser.redraw(cx);
    assert!(browser.bounds(cx, "url-field").is_some());
    assert!(browser.bounds(cx, "side-address").is_none());

    set_setting(&browser, cx, "tabAddressStyle", "compact");
    browser.redraw(cx);
    assert!(browser.bounds(cx, "url-field").is_none());
    assert!(browser.bounds(cx, "side-address").is_none());

    set_setting(&browser, cx, "addressBar", "sidebar");
    browser.redraw(cx);
    assert!(browser.bounds(cx, "url-field").is_none());
    assert!(browser.bounds(cx, "side-address").is_none());

    set_setting(&browser, cx, "tabAddressStyle", "separate");
    browser.redraw(cx);
    assert!(browser.bounds(cx, "side-address").is_some());
    assert!(browser.bounds(cx, "url-field").is_none());
}

#[gpui::test]
fn the_command_key_on_the_active_compact_row_enters_edit(cx: &mut TestAppContext) {
    let browser = open_with_style(cx, "compact");
    let tab = browser.new_tab(cx, "https://www.example.com/docs/page");
    browser.redraw(cx);
    assert_eq!(browser.active(), tab);
    browser.keys(cx, "cmd-l");
    assert_eq!(phase(&browser, cx), Some(Phase::Edit));
    assert!(panel_open(&browser, cx));
    browser.keys(cx, "escape");
    assert_eq!(phase(&browser, cx), None);
    assert!(!panel_open(&browser, cx));
}

#[gpui::test]
fn the_command_key_on_a_new_tab_page_keeps_the_centred_bar(cx: &mut TestAppContext) {
    let browser = open_with_style(cx, "compact");
    browser.new_tab(cx, "");
    browser.redraw(cx);
    browser.keys(cx, "cmd-l");
    assert_eq!(phase(&browser, cx), None);
    assert!(field_focused(&browser, cx));
    assert!(browser.view(cx, |view| view.panel.is_hero()));
}

pub(super) fn edit_in_row(browser: &Browser, cx: &mut TestAppContext, tab: &TabId) {
    browser.click(cx, tab_row_selector(tab));
    browser.click(cx, tab_row_selector(tab));
    assert_eq!(phase(browser, cx), Some(Phase::InlineEdit));
}

pub(super) fn field_focused(browser: &Browser, cx: &mut TestAppContext) -> bool {
    browser
        .handle
        .update(cx, |view, window, cx| {
            view.panel.input.focus_handle(cx).is_focused(window)
        })
        .expect("the window is open")
}

pub(super) fn field_text(browser: &Browser, cx: &mut TestAppContext) -> String {
    browser
        .view(cx, |view| view.panel.input.clone())
        .read_with(cx, |input, _| input.text().to_owned())
}

pub(super) fn navigations(browser: &Browser, tab: &TabId) -> Vec<String> {
    browser
        .host
        .calls()
        .into_iter()
        .filter_map(|call| match call {
            HostCall::Navigate { tab: t, input, .. } if t == *tab => Some(input),
            _ => None,
        })
        .collect()
}

pub(super) fn tile_selector(tab: &TabId) -> &'static str {
    Box::leak(format!("tile:{tab}").into_boxed_str())
}

pub(super) fn bubble_open(browser: &Browser, cx: &mut TestAppContext) -> bool {
    browser.view(cx, |view| {
        view.ui()
            .top_app_expansion
            .as_ref()
            .is_some_and(|(_, open, _)| *open)
    })
}

pub(super) fn open_with_top_app(cx: &mut TestAppContext) -> (Browser, TabId, TabId) {
    let browser = open_with_style(cx, "compact");
    let app = browser.new_tab(cx, "https://app.example.com/inbox");
    browser.set_pin(cx, &app, Some(TabPin::TILE));
    let other = browser.new_tab(cx, "https://www.example.com/other");
    browser.settle_tiles(cx);
    (browser, app, other)
}

#[gpui::test]
fn a_page_press_ends_inline_editing_and_gives_the_page_the_keys(cx: &mut TestAppContext) {
    let browser = open_with_style(cx, "compact");
    let tab = browser.new_tab(cx, "https://www.example.com/docs/page");
    browser.redraw(cx);
    edit_in_row(&browser, cx, &tab);
    assert!(field_focused(&browser, cx));

    page_press(&browser, cx);
    assert_eq!(phase(&browser, cx), None);
    assert!(!field_focused(&browser, cx));
}

#[gpui::test]
fn escape_ends_inline_editing_and_gives_the_page_the_keys(cx: &mut TestAppContext) {
    let browser = open_with_style(cx, "compact");
    let tab = browser.new_tab(cx, "https://www.example.com/docs/page");
    browser.redraw(cx);
    edit_in_row(&browser, cx, &tab);
    assert!(field_focused(&browser, cx));

    browser.keys(cx, "escape");
    assert_eq!(phase(&browser, cx), None);
    assert_eq!(browser.active(), tab);
    assert!(!field_focused(&browser, cx));
}

#[gpui::test]
fn enter_in_an_untouched_row_never_opens_the_address_of_an_earlier_tab(cx: &mut TestAppContext) {
    let browser = open_with_style(cx, "compact");
    let first = browser.new_tab(cx, "https://first.example.com/");
    browser.redraw(cx);
    browser.keys(cx, "cmd-l");
    browser.keys(cx, "escape");
    let second = browser.new_tab(cx, "https://second.example.com/");
    browser.redraw(cx);
    edit_in_row(&browser, cx, &second);

    browser.keys(cx, "enter");
    assert_eq!(phase(&browser, cx), None);
    assert_eq!(
        navigations(&browser, &second).last().map(String::as_str),
        Some("https://second.example.com/")
    );
    assert!(
        navigations(&browser, &first)
            .iter()
            .all(|url| !url.contains("second"))
    );
}

#[gpui::test]
fn an_address_typed_in_the_row_opens_in_that_tab(cx: &mut TestAppContext) {
    let browser = open_with_style(cx, "compact");
    let tab = browser.new_tab(cx, "https://www.example.com/docs/page");
    browser.redraw(cx);
    edit_in_row(&browser, cx, &tab);
    browser.typed(cx, "typed.example.org/path");
    browser.keys(cx, "enter");
    assert_eq!(phase(&browser, cx), None);
    assert_eq!(
        navigations(&browser, &tab).last().map(String::as_str),
        Some("https://typed.example.org/path")
    );
}

#[gpui::test]
fn a_press_in_the_field_starts_rename_after_the_suggestions_panel_was_open(
    cx: &mut TestAppContext,
) {
    let _clock = SteppedClock::start();
    let browser = open_with_style(cx, "compact");
    let tab = browser.new_tab(cx, "https://www.example.com/docs/page");
    browser.redraw(cx);
    browser.keys(cx, "cmd-l");
    assert_eq!(phase(&browser, cx), Some(Phase::Edit));
    browser.redraw(cx);
    crate::sidebar::motion_clock::advance(std::time::Duration::from_secs(1));
    browser.redraw(cx);
    browser.click(cx, tab_row_selector(&tab));
    assert_eq!(phase(&browser, cx), None);
    assert!(!panel_open(&browser, cx));
    edit_in_row(&browser, cx, &tab);
    browser.click(cx, tab_row_selector(&tab));
    assert!(rename_open(&browser, cx));
    assert_eq!(phase(&browser, cx), None);
}

#[gpui::test]
fn a_press_on_an_active_new_tab_row_never_edits_in_the_row(cx: &mut TestAppContext) {
    let browser = open_with_style(cx, "compact");
    let tab = browser.new_tab(cx, "");
    browser.redraw(cx);
    browser.click(cx, tab_row_selector(&tab));
    browser.click(cx, tab_row_selector(&tab));
    assert_eq!(phase(&browser, cx), None);
}

#[gpui::test]
fn copy_takes_the_address_the_active_row_shows(cx: &mut TestAppContext) {
    let browser = open_with_style(cx, "compact");
    let tab = browser.new_tab(cx, "https://www.example.com/docs/page");
    browser.redraw(cx);
    browser.click(cx, tab_row_selector(&tab));
    browser.keys(cx, "cmd-c");
    assert_eq!(
        cx.read_from_clipboard().and_then(|item| item.text()),
        Some("https://www.example.com/docs/page".to_owned())
    );
}

#[gpui::test]
fn a_selected_top_app_expands_then_edits_in_its_bubble(cx: &mut TestAppContext) {
    let (browser, app, _) = open_with_top_app(cx);
    browser.click(cx, tile_selector(&app));
    assert_eq!(browser.active(), app);
    assert_eq!(phase(&browser, cx), None);
    assert!(!bubble_open(&browser, cx));

    cx.executor()
        .advance_clock(std::time::Duration::from_secs(5));
    browser.click(cx, tile_selector(&app));
    assert_eq!(phase(&browser, cx), Some(Phase::Full));
    assert!(bubble_open(&browser, cx));

    browser.settle_tiles(cx);
    browser.click(cx, tile_selector(&app));
    assert_eq!(phase(&browser, cx), Some(Phase::InlineEdit));
    assert!(bubble_open(&browser, cx));
    assert!(!rename_open(&browser, cx));
}

#[gpui::test]
fn a_press_beside_the_field_of_a_top_app_keeps_the_typed_address(cx: &mut TestAppContext) {
    let (browser, app, _) = open_with_top_app(cx);
    for _ in 0..3 {
        browser.click(cx, tile_selector(&app));
        browser.settle_tiles(cx);
    }
    assert_eq!(phase(&browser, cx), Some(Phase::InlineEdit));
    browser.typed(cx, "typed.example.org");
    let bubble = browser.drawn(cx, tile_selector(&app));
    browser.click_at(
        cx,
        gpui::point(bubble.left() + gpui::px(4.), bubble.center().y),
    );
    assert_eq!(phase(&browser, cx), Some(Phase::InlineEdit));
    assert_eq!(field_text(&browser, cx), "typed.example.org");
}

#[gpui::test]
fn a_page_press_closes_the_bubble_of_a_top_app(cx: &mut TestAppContext) {
    let (browser, app, _) = open_with_top_app(cx);
    browser.click(cx, tile_selector(&app));
    browser.click(cx, tile_selector(&app));
    assert!(bubble_open(&browser, cx));
    page_press(&browser, cx);
    assert_eq!(phase(&browser, cx), None);
    assert!(!bubble_open(&browser, cx));
}

#[gpui::test]
fn a_shift_press_on_another_top_app_leaves_the_active_address_closed(cx: &mut TestAppContext) {
    let (browser, app, other) = open_with_top_app(cx);
    assert_eq!(browser.active(), other);
    browser.click_with(cx, tile_selector(&app), gpui::Modifiers::shift());
    assert_eq!(phase(&browser, cx), None);
    assert!(!panel_open(&browser, cx));
}

#[gpui::test]
fn an_active_top_app_in_the_top_strip_opens_the_panel_for_its_address(cx: &mut TestAppContext) {
    let _clock = SteppedClock::start();
    let browser = open_top_strip_compact(cx);
    let app = browser.new_tab(cx, "https://app.example.com/inbox");
    browser.set_pin(cx, &app, Some(TabPin::TILE));
    browser.settle_strip(cx);
    assert_eq!(browser.active(), app);
    browser.click(cx, strip_pin_selector(&app));
    assert!(panel_open(&browser, cx));
    assert_ne!(phase(&browser, cx), Some(Phase::InlineEdit));
}

pub(super) fn strip_pin_selector(tab: &TabId) -> &'static str {
    Box::leak(format!("strip-pin-icon:{tab}").into_boxed_str())
}

#[gpui::test]
fn the_active_chip_keeps_its_shape_without_glass(cx: &mut TestAppContext) {
    let _clock = SteppedClock::start();
    let browser = open_top_strip_compact(cx);
    set_setting(&browser, cx, "interfaceStyle", "classic");
    browser.new_tab(cx, "https://www.example.com/docs/page");
    browser.settle_strip(cx);
    assert!(browser.bounds(cx, "strip-selected-body").is_some());
}

#[gpui::test]
fn a_shift_press_in_the_field_opens_the_suggestions_panel(cx: &mut TestAppContext) {
    let browser = open_with_style(cx, "compact");
    let tab = browser.new_tab(cx, "https://www.example.com/docs/page");
    browser.redraw(cx);
    edit_in_row(&browser, cx, &tab);
    browser.click_with(cx, tab_row_selector(&tab), gpui::Modifiers::shift());
    assert!(panel_open(&browser, cx));
    assert_eq!(phase(&browser, cx), Some(Phase::Edit));
}
