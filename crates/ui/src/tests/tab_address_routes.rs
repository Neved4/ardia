use std::time::Duration;

use gpui::accesskit::{Action as A11yAction, Role};
use gpui::{Focusable, Modifiers, TestAppContext, point, px};
use state::model::Orientation;
use state::settings::SettingsPatch;
use state::{Action, TabId};

use super::bar_key_loss::second_window;
use super::sidebar_peek_holds::{hide_sidebar, peek_out};
use super::support::{
    Browser, SteppedClock, activate, float_the_sidebar, id_selector, outlast_page_focus_wait,
    page_holds_focus, peeking, tab_row_selector,
};
use super::tab_address_style::*;
use crate::msg::{Msg, RenameTarget};
use crate::omnibox::Variant;
use crate::sidebar::compact_address::Phase;
use crate::sidebar::tab_strip::{PEEK_CLOSE_DEBOUNCE, PEEK_IN, with_peek};

const PAGE: &str = "https://www.example.com/docs/page";

pub(super) fn compact_page(cx: &mut TestAppContext) -> (Browser, TabId) {
    let browser = open_with_style(cx, "compact");
    let tab = browser.new_tab(cx, PAGE);
    browser.redraw(cx);
    (browser, tab)
}

fn bar_variant(browser: &Browser, cx: &mut TestAppContext) -> Variant {
    browser.view(cx, |view| view.panel.variant)
}

fn pane_selector(tab: &TabId) -> &'static str {
    id_selector("split-pane", tab.as_str())
}

fn speak_press(browser: &Browser, cx: &mut TestAppContext) {
    let mut visual = browser.visual(cx);
    visual.update(|window, _| window.activate_a11y_for_tests());
    visual.run_until_parked();
    visual.update(|window, cx| {
        window.refresh();
        cx.refresh_windows();
    });
    visual.run_until_parked();
    let tree = visual
        .update(|window, _| window.a11y_tree_for_tests())
        .expect("an accessibility tree");
    let (node, _) = tree
        .nodes
        .into_iter()
        .find(|(_, node)| node.role() == Role::Tab && node.is_selected() == Some(true))
        .expect("the active tab is spoken");
    visual.update(|window, cx| window.perform_a11y_action_for_tests(node, A11yAction::Click, cx));
    visual.run_until_parked();
}

#[gpui::test]
fn a_plain_press_on_the_active_row_lets_go_of_a_selection(cx: &mut TestAppContext) {
    let browser = open_with_style(cx, "compact");
    let other = browser.new_tab(cx, "https://other.example.com/");
    let tab = browser.new_tab(cx, PAGE);
    browser.redraw(cx);
    browser.select_tabs(cx, vec![tab.clone(), other.clone()]);
    browser.click(cx, tab_row_selector(&tab));
    browser.keys(cx, "cmd-w");
    assert!(browser.state().tab(tab.as_str()).is_none());
    assert!(
        browser.state().tab(other.as_str()).is_some(),
        "only the pressed tab closes"
    );
}

#[gpui::test]
fn text_typed_in_the_row_never_runs_a_command_it_happens_to_name(cx: &mut TestAppContext) {
    let (browser, tab) = compact_page(cx);
    let tabs = browser.tab_count();
    edit_in_row(&browser, cx, &tab);
    browser.typed(cx, "New Tab");
    browser.keys(cx, "enter");
    assert_eq!(browser.tab_count(), tabs);
    let went = navigations(&browser, &tab);
    assert!(
        went.last()
            .is_some_and(|url| url.contains("New+Tab") || url.contains("New%20Tab")),
        "the text is searched in the tab: {went:?}"
    );
    assert_eq!(phase(&browser, cx), None);
}

#[gpui::test]
fn text_typed_in_the_row_lists_no_suggestions(cx: &mut TestAppContext) {
    let (browser, tab) = compact_page(cx);
    edit_in_row(&browser, cx, &tab);
    browser.typed(cx, "example");
    assert_eq!(field_text(&browser, cx), "example");
    assert!(browser.view(cx, |view| view.panel.result.items.is_empty()));
    browser.keys(cx, "down");
    assert_eq!(field_text(&browser, cx), "example");
}

pub(super) fn page_with_the_keyboard(cx: &mut TestAppContext) -> (Browser, TabId) {
    let (browser, tab) = compact_page(cx);
    let view = std::ptr::NonNull::<u8>::dangling().as_ptr().cast();
    browser
        .host
        .set_native_views(tab.clone(), Some(engine::NativeViewHandle(view)), None);
    browser.redraw(cx);
    outlast_page_focus_wait(cx);
    browser.update(cx, |view, window, cx| {
        let page = view
            .natives
            .focus_handle(&tab, cx)
            .expect("the page is native");
        window.focus(&page, cx);
    });
    browser.redraw(cx);
    assert!(page_holds_focus(&browser, cx, &tab));
    (browser, tab)
}

pub(super) fn before_the_page(
    browser: &Browser,
    cx: &mut TestAppContext,
    key: &'static str,
) -> bool {
    let taken = cx.simulate_key_down_before_native_view(
        browser.handle.into(),
        gpui::KeyDownEvent {
            keystroke: gpui::Keystroke::parse(key).expect("a keystroke"),
            is_held: false,
            prefer_character_input: false,
        },
    );
    cx.run_until_parked();
    taken
}

#[gpui::test]
fn copy_takes_the_shown_address_before_the_page_can_take_the_key(cx: &mut TestAppContext) {
    let (browser, tab) = page_with_the_keyboard(cx);
    assert!(
        !before_the_page(&browser, cx, "cmd-c"),
        "the page copies its own selection"
    );
    browser.click(cx, tab_row_selector(&tab));
    assert!(page_holds_focus(&browser, cx, &tab));
    assert!(before_the_page(&browser, cx, "cmd-c"));
    let copied = cx.read_from_clipboard().and_then(|item| item.text());
    assert_eq!(copied.as_deref(), Some(PAGE));
}

#[gpui::test]
fn escape_brings_the_host_back_before_the_page_can_take_the_key(cx: &mut TestAppContext) {
    let (browser, tab) = page_with_the_keyboard(cx);
    assert!(!before_the_page(&browser, cx, "escape"));
    browser.click(cx, tab_row_selector(&tab));
    assert!(before_the_page(&browser, cx, "escape"));
    assert_eq!(phase(&browser, cx), None);
}

#[gpui::test]
fn another_app_taking_key_keeps_the_command_bar_beside_the_row(cx: &mut TestAppContext) {
    let (browser, _) = compact_page(cx);
    browser.keys(cx, "cmd-l");
    browser.typed(cx, "draft");
    browser.visual(cx).deactivate_window();
    cx.run_until_parked();
    browser.update(cx, |_, window, _| window.activate_window());
    cx.run_until_parked();
    assert!(panel_open(&browser, cx));
    assert_eq!(phase(&browser, cx), Some(Phase::Edit));
    assert!(field_text(&browser, cx).starts_with("draft"));
}

#[gpui::test]
fn another_app_taking_key_ends_editing_inside_the_row(cx: &mut TestAppContext) {
    let (browser, tab) = compact_page(cx);
    edit_in_row(&browser, cx, &tab);
    browser.visual(cx).deactivate_window();
    cx.run_until_parked();
    assert_eq!(phase(&browser, cx), None);
}

#[gpui::test]
fn the_command_key_carries_a_draft_from_the_row_into_the_command_bar(cx: &mut TestAppContext) {
    let (browser, tab) = compact_page(cx);
    edit_in_row(&browser, cx, &tab);
    browser.typed(cx, "example.org/in-progress");
    browser.keys(cx, "cmd-l");
    assert!(panel_open(&browser, cx));
    assert_eq!(field_text(&browser, cx), "example.org/in-progress");
}

#[gpui::test]
fn a_shift_press_carries_a_draft_from_a_top_app_into_the_command_bar(cx: &mut TestAppContext) {
    let _clock = SteppedClock::start();
    let (browser, app, _) = open_with_top_app(cx);
    for _ in 0..3 {
        browser.click(cx, tile_selector(&app));
        browser.settle_tiles(cx);
    }
    assert_eq!(phase(&browser, cx), Some(Phase::InlineEdit));
    browser.typed(cx, "example.org/in-progress");
    browser.click_with(cx, tile_selector(&app), Modifiers::shift());
    assert!(panel_open(&browser, cx));
    assert_eq!(field_text(&browser, cx), "example.org/in-progress");
}

#[gpui::test]
fn separate_keeps_the_command_bar_when_a_rename_starts(cx: &mut TestAppContext) {
    let browser = open_with_style(cx, "separate");
    let tab = browser.new_tab(cx, PAGE);
    browser.redraw(cx);
    browser.keys(cx, "cmd-l");
    browser.typed(cx, "draft");
    browser.update(cx, |view, window, cx| {
        view.handle(Msg::Rename(Some(RenameTarget::Tab(tab))), window, cx)
    });
    assert!(panel_open(&browser, cx));
}

#[gpui::test]
fn a_split_half_in_the_sidebar_shows_and_edits_its_address(cx: &mut TestAppContext) {
    let _clock = SteppedClock::start();
    let (browser, tab) = compact_page(cx);
    let other = browser.new_tab(cx, "https://other.example.com/");
    browser.split_tabs(cx, vec![other, tab.clone()], Orientation::Horizontal);
    browser.activate_tab(cx, &tab);
    browser.settle_rows(cx);
    assert!(
        crate::sidebar::compact_address::row_bounds(browser.window.as_str(), &tab).is_some(),
        "the half records where it is"
    );
    browser.click(cx, pane_selector(&tab));
    assert_eq!(phase(&browser, cx), Some(Phase::Full));
    browser.click(cx, pane_selector(&tab));
    assert_eq!(phase(&browser, cx), Some(Phase::InlineEdit));
    browser.redraw(cx);
    assert!(browser.bounds(cx, "compact-field").is_some());
}

#[gpui::test]
fn the_icon_of_a_split_chip_counts_as_its_row(cx: &mut TestAppContext) {
    let _clock = SteppedClock::start();
    let browser = open_top_strip_compact(cx);
    let other = browser.new_tab(cx, "https://other.example.com/");
    let tab = browser.new_tab(cx, PAGE);
    browser.split_tabs(cx, vec![other, tab.clone()], Orientation::Horizontal);
    browser.activate_tab(cx, &tab);
    browser.settle_strip(cx);
    let title = browser.drawn(cx, id_selector("strip-split-title", tab.as_str()));
    let icon = point(title.origin.x - px(12.0), title.center().y);
    browser.click_at(cx, icon);
    assert_eq!(phase(&browser, cx), Some(Phase::Full));
    browser.click_at(cx, icon);
    assert_eq!(phase(&browser, cx), Some(Phase::InlineEdit));
}

fn pass(cx: &mut TestAppContext, by: Duration) {
    crate::sidebar::motion_clock::advance(by);
    cx.executor().advance_clock(by);
    cx.run_until_parked();
}

#[gpui::test]
fn editing_in_the_row_holds_a_peeking_sidebar_open(cx: &mut TestAppContext) {
    let _clock = SteppedClock::start();
    let (browser, tab) = compact_page(cx);
    hide_sidebar(&browser, cx);
    peek_out(&browser, cx);
    edit_in_row(&browser, cx, &tab);
    let page = point(px(900.0), px(500.0));
    browser
        .visual(cx)
        .simulate_mouse_move(page, None, Modifiers::none());
    browser.update(cx, |view, window, cx| {
        view.handle(Msg::EdgeHover(false), window, cx);
    });
    pass(cx, Duration::from_millis(400));
    browser.redraw(cx);
    assert!(
        peeking(&browser),
        "the sidebar stays while the address is edited"
    );

    browser.keys(cx, "escape");
    browser.redraw(cx);
    pass(cx, Duration::from_millis(400));
    browser.redraw(cx);
    assert!(!peeking(&browser), "and leaves once editing ends");
}

#[gpui::test]
fn the_top_strip_keeps_the_chosen_place_of_the_command_bar(cx: &mut TestAppContext) {
    let _clock = SteppedClock::start();
    let browser = open_top_strip_compact(cx);
    set_setting(&browser, cx, "commandBarPlacement", "centred");
    browser.new_tab(cx, PAGE);
    browser.settle_strip(cx);
    browser.keys(cx, "cmd-l");
    assert_eq!(bar_variant(&browser, cx), Variant::Floating);
}

#[gpui::test]
fn a_row_scrolled_out_of_the_list_anchors_nothing(cx: &mut TestAppContext) {
    let browser = open_with_style(cx, "compact");
    let tab = browser.new_tab(cx, PAGE);
    for n in 0..60 {
        browser.dispatch_new_tab(&format!("https://site{n}.example/"));
    }
    browser.activate_tab(cx, &tab);
    browser.settle_rows(cx);
    let recorded = |browser: &Browser| {
        crate::sidebar::compact_address::row_bounds(browser.window.as_str(), &tab)
    };
    assert!(recorded(&browser).is_some());
    let list = browser.drawn(cx, "sidebar-list");
    for _ in 0..12 {
        browser.visual(cx).simulate_event(gpui::ScrollEvent {
            position: list.center(),
            delta: gpui::ScrollDelta::Pixels(point(px(0.0), px(-200.0))),
            ..Default::default()
        });
        browser.redraw(cx);
    }
    assert_eq!(recorded(&browser), None);
}

#[gpui::test]
fn three_presses_in_the_command_bar_never_rename_a_top_app(cx: &mut TestAppContext) {
    let _clock = SteppedClock::start();
    let (browser, app, _) = open_with_top_app(cx);
    browser.click(cx, tile_selector(&app));
    browser.settle_tiles(cx);
    browser.keys(cx, "cmd-l");
    browser.redraw(cx);
    crate::sidebar::motion_clock::advance(Duration::from_secs(1));
    browser.redraw(cx);
    let field = browser.drawn(cx, "command-field");
    let mut visual = browser.visual(cx);
    for click_count in 1..=3 {
        visual.simulate_event(gpui::MouseDownEvent {
            button: gpui::MouseButton::Left,
            position: field.center(),
            modifiers: Modifiers::none(),
            click_count,
            first_mouse: false,
        });
        visual.simulate_event(gpui::MouseUpEvent {
            button: gpui::MouseButton::Left,
            position: field.center(),
            modifiers: Modifiers::none(),
            click_count,
        });
    }
    visual.run_until_parked();
    assert!(!rename_open(&browser, cx));
    assert!(panel_open(&browser, cx));
}

#[gpui::test]
fn a_spoken_press_on_the_active_chip_shows_its_address(cx: &mut TestAppContext) {
    let _clock = SteppedClock::start();
    let browser = open_top_strip_compact(cx);
    browser.new_tab(cx, PAGE);
    browser.settle_strip(cx);
    speak_press(&browser, cx);
    assert_eq!(phase(&browser, cx), Some(Phase::Full));
}

#[gpui::test]
fn a_spoken_press_on_an_active_icon_tile_opens_the_command_bar(cx: &mut TestAppContext) {
    let _clock = SteppedClock::start();
    let (browser, app, _) = open_with_top_app(cx);
    set_setting(&browser, cx, "tabLayout", "top");
    browser.act(cx, Action::ActivateTab { tab: app });
    browser.settle_strip(cx);
    speak_press(&browser, cx);
    assert!(panel_open(&browser, cx));
}

#[gpui::test]
fn editing_in_a_chip_holds_a_peeking_strip_open(cx: &mut TestAppContext) {
    let _clock = SteppedClock::start();
    let browser = open_top_strip_compact(cx);
    let tab = browser.new_tab(cx, PAGE);
    browser.act(
        cx,
        Action::UpdateSettings {
            patch: SettingsPatch::new().set("autoHideTabs", true),
            from_sync: false,
        },
    );
    browser.update(cx, |view, _, _| view.snap_dock(0.0));
    browser.redraw(cx);
    let out = |browser: &Browser| with_peek(&browser.window, |peek| peek.out);
    browser
        .visual(cx)
        .simulate_mouse_move(point(px(200.0), px(2.0)), None, Modifiers::none());
    assert!(out(&browser));
    crate::sidebar::motion_clock::advance(PEEK_IN);
    browser.settle_strip(cx);
    browser.click(cx, strip_tab_selector(&tab));
    browser.click(cx, strip_tab_selector(&tab));
    assert_eq!(phase(&browser, cx), Some(Phase::InlineEdit));
    browser
        .visual(cx)
        .simulate_mouse_move(point(px(500.0), px(500.0)), None, Modifiers::none());
    for _ in 0..3 {
        pass(cx, PEEK_CLOSE_DEBOUNCE);
        browser.redraw(cx);
    }
    assert!(out(&browser), "the strip stays while the address is edited");
}

#[gpui::test]
fn the_command_bar_opens_beside_a_row_of_a_floating_sidebar(cx: &mut TestAppContext) {
    let _clock = SteppedClock::start();
    let (browser, tab) = compact_page(cx);
    float_the_sidebar(&browser, cx);
    let row = browser.drawn(cx, tab_row_selector(&tab));
    browser.keys(cx, "cmd-l");
    browser.redraw(cx);
    crate::sidebar::motion_clock::advance(Duration::from_secs(1));
    browser.redraw(cx);
    let field = browser.drawn(cx, "command-field");
    assert!(
        field.origin.x >= row.origin.x + row.size.width,
        "the bar {field:?} leaves the row {row:?} uncovered"
    );
}

#[gpui::test]
fn separate_keeps_the_title_of_a_split_chip_while_it_is_renamed(cx: &mut TestAppContext) {
    let _clock = SteppedClock::start();
    let browser = open_with_style(cx, "separate");
    set_setting(&browser, cx, "tabLayout", "top");
    let other = browser.new_tab(cx, "https://other.example.com/");
    let tab = browser.new_tab(cx, PAGE);
    browser.split_tabs(cx, vec![other, tab.clone()], Orientation::Horizontal);
    browser.activate_tab(cx, &tab);
    browser.settle_strip(cx);
    let title = id_selector("strip-split-title", tab.as_str());
    let before = browser.drawn(cx, title);
    browser.update(cx, |view, window, cx| {
        view.handle(Msg::Rename(Some(RenameTarget::Tab(tab))), window, cx)
    });
    browser.redraw(cx);
    assert_eq!(browser.drawn(cx, title), before);
}

#[gpui::test]
fn another_window_closing_the_command_bar_brings_the_host_back(cx: &mut TestAppContext) {
    let (browser, _) = compact_page(cx);
    browser.keys(cx, "cmd-l");
    assert_eq!(phase(&browser, cx), Some(Phase::Edit));
    let other = second_window(&browser, cx);
    browser.visual(cx).deactivate_window();
    cx.run_until_parked();
    activate(cx, other.into());
    cx.run_until_parked();
    browser.redraw(cx);
    assert!(!panel_open(&browser, cx));
    assert_eq!(phase(&browser, cx), None);
}

#[gpui::test]
fn picking_the_current_tab_by_number_brings_the_host_back(cx: &mut TestAppContext) {
    let (browser, tab) = compact_page(cx);
    browser.keys(cx, "cmd-l");
    browser.activate_tab(cx, &tab);
    browser.redraw(cx);
    assert!(!panel_open(&browser, cx));
    assert_eq!(phase(&browser, cx), None);
}

fn right_click(browser: &Browser, cx: &mut TestAppContext, selector: &'static str) {
    let at = browser.drawn(cx, selector).center();
    let mut visual = browser.visual(cx);
    visual.simulate_mouse_down(at, gpui::MouseButton::Right, Modifiers::none());
    visual.simulate_mouse_up(at, gpui::MouseButton::Right, Modifiers::none());
    visual.run_until_parked();
    browser.redraw(cx);
}

pub(super) fn copied(cx: &mut TestAppContext) -> Option<String> {
    cx.read_from_clipboard().and_then(|item| item.text())
}

#[gpui::test]
fn copy_in_the_find_field_takes_its_own_text(cx: &mut TestAppContext) {
    let (browser, tab) = compact_page(cx);
    browser.click(cx, tab_row_selector(&tab));
    browser.keys(cx, "cmd-f");
    browser.redraw(cx);
    assert_eq!(phase(&browser, cx), Some(Phase::Full));
    assert!(browser.update(cx, |view, window, cx| {
        view.find_input.focus_handle(cx).is_focused(window)
    }));
    browser.typed(cx, "needle");
    browser.keys(cx, "cmd-a");
    browser.keys(cx, "cmd-c");
    assert_eq!(copied(cx).as_deref(), Some("needle"));
}

#[gpui::test]
fn only_the_plain_copy_keys_take_the_shown_address(cx: &mut TestAppContext) {
    let (browser, tab) = page_with_the_keyboard(cx);
    let keys = ["cmd-alt-c", "cmd-ctrl-c"];
    let without = keys.map(|key| before_the_page(&browser, cx, key));
    cx.write_to_clipboard(gpui::ClipboardItem::new_string("before".into()));
    browser.click(cx, tab_row_selector(&tab));
    for (key, before) in keys.into_iter().zip(without) {
        assert_eq!(before_the_page(&browser, cx, key), before, "{key}");
        assert_eq!(phase(&browser, cx), Some(Phase::Full), "{key}");
    }
    assert_eq!(copied(cx).as_deref(), Some("before"));
}

#[gpui::test]
fn escape_closes_a_menu_over_the_shown_address_first(cx: &mut TestAppContext) {
    let (browser, tab) = page_with_the_keyboard(cx);
    browser.click(cx, tab_row_selector(&tab));
    right_click(&browser, cx, tab_row_selector(&tab));
    assert!(browser.view(cx, |view| view.ui.menu.is_some()));
    let early = before_the_page(&browser, cx, "escape");
    if !early {
        browser.keys(cx, "escape");
    }
    assert!(browser.view(cx, |view| view.ui.menu.is_none()));
}

#[gpui::test]
fn one_escape_ends_edited_text_in_the_tab(cx: &mut TestAppContext) {
    let (browser, tab) = compact_page(cx);
    edit_in_row(&browser, cx, &tab);
    browser.typed(cx, "abc");
    browser.keys(cx, "escape");
    assert_eq!(phase(&browser, cx), None);
}

#[gpui::test]
fn a_press_on_a_dock_tile_lets_go_of_a_selection(cx: &mut TestAppContext) {
    let _clock = SteppedClock::start();
    let browser = open_top_strip_compact(cx);
    let app = browser.new_tab(cx, "https://app.example.com/");
    browser.set_pin(cx, &app, Some(state::model::TabPin::TILE));
    let other = browser.new_tab(cx, PAGE);
    browser.activate_tab(cx, &app);
    browser.settle_strip(cx);
    browser.select_tabs(cx, vec![app.clone(), other]);
    browser.click(cx, strip_pin_selector(&app));
    let selection = browser
        .state()
        .window(browser.window.as_str())
        .map(|w| w.chrome.selection.clone());
    assert!(selection.is_some_and(|it| it.is_empty()));
}

#[gpui::test]
fn two_presses_on_the_edge_of_a_chip_reach_editing(cx: &mut TestAppContext) {
    let _clock = SteppedClock::start();
    let browser = open_top_strip_compact(cx);
    browser.new_tab(cx, "https://other.example.com/");
    let tab = browser.new_tab(cx, PAGE);
    browser.settle_strip(cx);
    let chip = browser.drawn(cx, strip_tab_selector(&tab));
    let edge = point(chip.origin.x - px(1.0), chip.center().y);
    for _ in 0..2 {
        browser.visual(cx).simulate_click(edge, Modifiers::none());
        browser.redraw(cx);
    }
    assert_eq!(phase(&browser, cx), Some(Phase::InlineEdit));
}

#[gpui::test]
fn a_spoken_press_on_a_plain_row_and_a_top_app_shows_the_address(cx: &mut TestAppContext) {
    let (browser, tab) = compact_page(cx);
    speak_press(&browser, cx);
    assert_eq!(phase(&browser, cx), Some(Phase::Full));
    browser.set_pin(cx, &tab, Some(state::model::TabPin::TILE));
    browser.keys(cx, "escape");
    browser.redraw(cx);
    assert_eq!(phase(&browser, cx), None);
    speak_press(&browser, cx);
    assert_eq!(phase(&browser, cx), Some(Phase::Full));
}
