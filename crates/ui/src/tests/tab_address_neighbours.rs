use std::sync::Arc;

use gpui::accesskit::Role;
use gpui::{Modifiers, MouseButton, TestAppContext, point, px};
use state::actions::ProfilePatch;
use state::model::{Orientation, TabLayout, TabPin};
use state::settings::SettingsPatch;
use state::{Action, NewTab, TabId};

use super::sidebar_peek_holds::{hide_sidebar, peek_out};
use super::support::{Browser, SteppedClock, peeking, profile_of, tab_row_selector};
use super::tab_address_routes::{before_the_page, compact_page, copied, page_with_the_keyboard};
use super::tab_address_style::*;
use crate::sidebar::compact_address::Phase;

const EXTENSION_NEW_TAB: &str = "chrome-extension://abcdefghijklmnopabcdefghijklmnop/newtab.html";

fn visit(browser: &Browser, cx: &mut TestAppContext, url: &str, title: &str) {
    let profile = profile_of(browser);
    browser.act(
        cx,
        Action::RecordVisit {
            profile,
            url: url.into(),
            title: title.into(),
            favicon: None,
        },
    );
}

fn find_is_open(browser: &Browser, tab: &TabId) -> bool {
    browser
        .state()
        .tab(tab.as_str())
        .is_some_and(|tab| tab.live.find.open)
}

fn spoken_name(browser: &Browser, cx: &mut TestAppContext) -> String {
    browser.update(cx, |_, window, _| window.activate_a11y_for_tests());
    browser.redraw(cx);
    browser.update(cx, |_, window, _| {
        let tree = window.a11y_tree_for_tests().expect("an accessibility tree");
        let (_, node) = tree
            .nodes
            .iter()
            .find(|(_, node)| node.role() == Role::Tab && node.is_selected() == Some(true))
            .expect("the active tab is spoken");
        node.label().unwrap_or_default().to_owned()
    })
}

fn drag_onto(browser: &Browser, cx: &mut TestAppContext, tab: &TabId, down: f32) {
    let from = browser.drawn(cx, tab_row_selector(tab)).center();
    let mut visual = browser.visual(cx);
    visual.simulate_mouse_down(from, MouseButton::Left, Modifiers::none());
    for step in [12.0, down / 2.0, down] {
        let at = from + point(px(0.0), px(step));
        visual.simulate_mouse_move(at, MouseButton::Left, Modifiers::none());
        visual.run_until_parked();
        visual.update(|window, cx| {
            window.refresh();
            window.draw(cx);
        });
        visual.run_until_parked();
    }
    assert!(visual.update(|_, cx| cx.has_active_drag()));
    assert_eq!(
        phase(browser, &mut visual),
        None,
        "the address goes with the drag"
    );
    let end = from + point(px(0.0), px(down));
    visual.simulate_mouse_up(end, MouseButton::Left, Modifiers::none());
    visual.run_until_parked();
    browser.redraw(cx);
}

#[gpui::test]
fn a_page_press_that_ends_the_address_leaves_the_find_bar_open(cx: &mut TestAppContext) {
    let (browser, tab) = compact_page(cx);
    browser.click(cx, tab_row_selector(&tab));
    browser.keys(cx, "cmd-f");
    browser.redraw(cx);
    assert_eq!(phase(&browser, cx), Some(Phase::Full));
    assert!(find_is_open(&browser, &tab));
    page_press(&browser, cx);
    assert_eq!(phase(&browser, cx), None);
    assert!(find_is_open(&browser, &tab));
}

#[gpui::test]
fn a_page_press_that_ends_the_address_leaves_a_peek_open(cx: &mut TestAppContext) {
    let (browser, tab) = compact_page(cx);
    browser.open_peek(cx, "https://peek.example.com/", Some(tab.clone()));
    browser.redraw(cx);
    let peek = |browser: &Browser| {
        browser
            .state()
            .shown_peek(browser.window.as_str())
            .is_some()
    };
    assert!(peek(&browser));
    browser.click(cx, tab_row_selector(&tab));
    assert_eq!(phase(&browser, cx), Some(Phase::Full));
    page_press(&browser, cx);
    assert_eq!(phase(&browser, cx), None);
    assert!(peek(&browser));
}

#[gpui::test]
fn return_in_the_row_opens_in_its_tab_while_a_peek_is_open(cx: &mut TestAppContext) {
    let (browser, tab) = compact_page(cx);
    browser.open_peek(cx, "https://peek.example.com/", Some(tab.clone()));
    browser.redraw(cx);
    edit_in_row(&browser, cx, &tab);
    browser.typed(cx, "typed.example.org/path");
    browser.keys(cx, "enter");
    assert_eq!(
        navigations(&browser, &tab).last().map(String::as_str),
        Some("https://typed.example.org/path")
    );
}

#[gpui::test]
fn a_key_for_the_page_ends_the_shown_address_and_gives_copy_back(cx: &mut TestAppContext) {
    let (browser, tab) = page_with_the_keyboard(cx);
    let without = before_the_page(&browser, cx, "cmd-a");
    browser.click(cx, tab_row_selector(&tab));
    assert_eq!(phase(&browser, cx), Some(Phase::Full));
    assert_eq!(before_the_page(&browser, cx, "cmd-a"), without);
    assert_eq!(phase(&browser, cx), None);
    assert!(!before_the_page(&browser, cx, "cmd-c"));
}

#[gpui::test]
fn copy_never_takes_an_address_whose_sidebar_went_away(cx: &mut TestAppContext) {
    let _clock = SteppedClock::start();
    let (browser, tab) = page_with_the_keyboard(cx);
    hide_sidebar(&browser, cx);
    peek_out(&browser, cx);
    browser.click(cx, tab_row_selector(&tab));
    assert_eq!(phase(&browser, cx), Some(Phase::Full));
    let page = point(px(900.0), px(500.0));
    let mut visual = browser.visual(cx);
    visual.simulate_mouse_move(page, None, Modifiers::none());
    visual.run_until_parked();
    browser.update(cx, |view, window, cx| {
        view.handle(crate::msg::Msg::EdgeHover(false), window, cx);
    });
    for _ in 0..20 {
        cx.executor()
            .advance_clock(std::time::Duration::from_millis(100));
        crate::sidebar::motion_clock::advance(std::time::Duration::from_millis(100));
        cx.run_until_parked();
        browser.redraw(cx);
    }
    assert!(!peeking(&browser), "the sidebar is away again");
    cx.write_to_clipboard(gpui::ClipboardItem::new_string("before".into()));
    assert!(!before_the_page(&browser, cx, "cmd-c"));
    assert_eq!(copied(cx).as_deref(), Some("before"));
}

#[gpui::test]
fn dragging_the_active_tab_never_opens_its_address(cx: &mut TestAppContext) {
    let browser = open_with_style(cx, "compact");
    for n in 0..4 {
        browser.new_tab(cx, format!("https://{n}.example.com/").as_str());
    }
    let tab = browser.active();
    browser.settle_rows(cx);
    for clicks in [0, 0, 1] {
        for _ in 0..clicks {
            browser.click(cx, tab_row_selector(&tab));
            browser.settle_rows(cx);
        }
        drag_onto(&browser, cx, &tab, 60.0);
        browser.settle_rows(cx);
        assert_eq!(phase(&browser, cx), None);
    }
}

#[gpui::test]
fn a_tab_dragged_and_dropped_before_the_next_frame_keeps_its_host(cx: &mut TestAppContext) {
    let (browser, tab) = compact_page(cx);
    let from = browser.drawn(cx, tab_row_selector(&tab)).center();
    let near = from + point(px(0.0), px(8.0));
    let mut visual = browser.visual(cx);
    let dragged = visual.update(|window, cx| {
        let down = gpui::MouseDownEvent {
            button: MouseButton::Left,
            position: from,
            modifiers: Modifiers::none(),
            click_count: 1,
            first_mouse: false,
        };
        let moved = gpui::MouseMoveEvent {
            position: near,
            pressed_button: Some(MouseButton::Left),
            modifiers: Modifiers::none(),
        };
        let up = gpui::MouseUpEvent {
            button: MouseButton::Left,
            position: near,
            modifiers: Modifiers::none(),
            click_count: 1,
        };
        window.dispatch_event(gpui::PlatformInput::MouseDown(down), cx);
        window.dispatch_event(gpui::PlatformInput::MouseMove(moved), cx);
        let dragged = cx.has_active_drag();
        window.dispatch_event(gpui::PlatformInput::MouseUp(up), cx);
        dragged
    });
    visual.run_until_parked();
    assert!(dragged);
    browser.redraw(cx);
    assert_eq!(phase(&browser, cx), None);
}

#[gpui::test]
fn a_file_dragged_over_the_window_keeps_typed_text(cx: &mut TestAppContext) {
    let (browser, tab) = compact_page(cx);
    edit_in_row(&browser, cx, &tab);
    browser.typed(cx, "half typed");
    let at = browser.drawn(cx, tab_row_selector(&tab)).center();
    let mut visual = browser.visual(cx);
    visual.simulate_event(gpui::FileDropEvent::Entered {
        position: at,
        paths: gpui::ExternalPaths(vec![std::path::PathBuf::from("/tmp/a.txt")].into()),
    });
    visual.simulate_event(gpui::FileDropEvent::Pending { position: at });
    visual.run_until_parked();
    assert!(visual.update(|_, cx| cx.has_active_drag()));
    browser.redraw(cx);
    assert_eq!(phase(&browser, cx), Some(Phase::InlineEdit));
    assert_eq!(field_text(&browser, cx), "half typed");
}

#[gpui::test]
fn a_draft_carried_into_the_command_bar_lists_its_suggestions(cx: &mut TestAppContext) {
    let (browser, tab) = compact_page(cx);
    visit(
        &browser,
        cx,
        "https://gardening.example/",
        "Gardening notes",
    );
    edit_in_row(&browser, cx, &tab);
    browser.typed(cx, "gardening");
    browser.keys(cx, "cmd-l");
    browser.redraw(cx);
    assert_eq!(field_text(&browser, cx), "gardening");
    assert!(browser.view(cx, |view| {
        let rows = format!("{:?}", view.panel.result.items);
        rows.contains("gardening.example")
    }));
}

#[gpui::test]
fn an_untouched_address_in_the_command_bar_lists_what_it_always_did(cx: &mut TestAppContext) {
    let (browser, _) = compact_page(cx);
    visit(
        &browser,
        cx,
        "https://gardening.example/",
        "Gardening notes",
    );
    browser.keys(cx, "cmd-l");
    browser.redraw(cx);
    assert!(browser.view(cx, |view| view.panel.result.items.is_empty()));
}

#[gpui::test]
fn moving_the_tabs_to_the_top_ends_an_address_edited_in_a_top_app(cx: &mut TestAppContext) {
    let _clock = SteppedClock::start();
    let (browser, app, _) = open_with_top_app(cx);
    for _ in 0..3 {
        browser.click(cx, tile_selector(&app));
        browser.settle_tiles(cx);
    }
    assert_eq!(phase(&browser, cx), Some(Phase::InlineEdit));
    browser.set_tab_layout(cx, TabLayout::Top);
    browser.settle_strip(cx);
    assert_eq!(phase(&browser, cx), None);
}

#[gpui::test]
fn pinning_the_edited_tab_as_a_top_app_ends_the_edit(cx: &mut TestAppContext) {
    let _clock = SteppedClock::start();
    let (browser, tab) = compact_page(cx);
    edit_in_row(&browser, cx, &tab);
    browser.set_pin(cx, &tab, Some(TabPin::TILE));
    browser.settle_tiles(cx);
    assert_eq!(phase(&browser, cx), None);
    assert!(!field_focused(&browser, cx));
}

#[gpui::test]
fn a_top_app_beside_a_split_widens_inside_the_sidebar(cx: &mut TestAppContext) {
    let _clock = SteppedClock::start();
    let browser = open_with_style(cx, "compact");
    let apps: Vec<TabId> = ["mail", "chat", "docs"]
        .iter()
        .map(|name| browser.new_tab(cx, format!("https://{name}.example.com/").as_str()))
        .collect();
    for app in &apps {
        browser.set_pin(cx, app, Some(TabPin::TILE));
    }
    browser.split_tabs(cx, apps[..2].to_vec(), Orientation::Horizontal);
    browser.activate_tab(cx, &apps[2]);
    browser.settle_tiles(cx);
    let before = browser.drawn(cx, tile_selector(&apps[2]));
    let left = browser.drawn(cx, tile_selector(&apps[0])).left();
    browser.click(cx, tile_selector(&apps[2]));
    for _ in 0..6 {
        cx.executor()
            .advance_clock(std::time::Duration::from_millis(100));
        crate::sidebar::motion_clock::advance(std::time::Duration::from_millis(100));
        browser.redraw(cx);
    }
    assert!(bubble_open(&browser, cx));
    let after = browser.drawn(cx, tile_selector(&apps[2]));
    assert!(
        after.right() <= before.right() + px(1.0) && after.left() >= left - px(1.0),
        "{after:?} stays between {left:?} and {:?}",
        before.right()
    );
    assert!(after.size.width > before.size.width * 2.0, "{after:?}");
}

#[gpui::test]
fn an_empty_tab_a_page_opened_has_no_address_to_copy(cx: &mut TestAppContext) {
    let (browser, _) = compact_page(cx);
    let window = browser.window.clone();
    let tab = NewTab {
        by_page: true,
        ..NewTab::default()
    };
    browser.act(cx, Action::NewTab { window, tab });
    let blank = browser.active();
    assert!(browser.state().tabs[&blank].awaits_page_address());
    browser.redraw(cx);
    cx.write_to_clipboard(gpui::ClipboardItem::new_string("before".into()));
    browser.click(cx, tab_row_selector(&blank));
    assert_ne!(phase(&browser, cx), Some(Phase::Full));
    browser.keys(cx, "cmd-c");
    assert_eq!(copied(cx).as_deref(), Some("before"));
}

#[gpui::test]
fn an_extension_new_tab_page_keeps_its_address_out_of_the_row(cx: &mut TestAppContext) {
    let browser = open_with_style(cx, "compact");
    browser
        .host
        .set_extension_new_tab_page(Some(EXTENSION_NEW_TAB.to_owned()));
    let tab = browser.new_tab(cx, EXTENSION_NEW_TAB);
    browser.host.open_extension_new_tab_page_in(tab.clone());
    cx.run_until_parked();
    let titled = state::PageUpdate {
        title: Some("Start".into()),
        ..state::PageUpdate::default()
    };
    browser.update_page(cx, &tab, titled);
    browser.redraw(cx);
    assert_eq!(spoken_name(&browser, cx), "Start");
    browser.click(cx, tab_row_selector(&tab));
    assert_ne!(phase(&browser, cx), Some(Phase::Full));
}

#[gpui::test]
fn two_presses_in_the_gap_under_a_row_reach_editing(cx: &mut TestAppContext) {
    let (browser, tab) = compact_page(cx);
    let row = browser.drawn(cx, tab_row_selector(&tab));
    let edge = point(row.center().x, row.bottom() + px(0.5));
    for _ in 0..2 {
        browser.visual(cx).simulate_click(edge, Modifiers::none());
        browser.redraw(cx);
    }
    assert_eq!(phase(&browser, cx), Some(Phase::InlineEdit));
}

#[gpui::test]
fn the_active_tab_speaks_the_address_it_shows(cx: &mut TestAppContext) {
    let (browser, tab) = compact_page(cx);
    let titled = state::PageUpdate {
        title: Some("Handbook".into()),
        ..state::PageUpdate::default()
    };
    browser.update_page(cx, &tab, titled);
    assert_eq!(spoken_name(&browser, cx), "Handbook, example.com");
    browser.click(cx, tab_row_selector(&tab));
    let shown = spoken_name(&browser, cx);
    assert!(shown.starts_with("Handbook, "), "{shown}");
    assert!(shown.contains("example.com/docs/page"), "{shown}");
}

#[gpui::test]
fn text_typed_in_a_brightly_tinted_sidebar_has_the_ink_of_its_rows(cx: &mut TestAppContext) {
    let browser = open_with_style(cx, "compact");
    browser.patch(
        cx,
        SettingsPatch::new()
            .set("appearance", "dark")
            .set("spacesFollowAppearance", false),
    );
    let green =
        serde_json::json!({"a": 1, "r": 86.0 / 255.0, "g": 164.0 / 255.0, "b": 112.0 / 255.0});
    let theme: theme::ProfileTheme = serde_json::from_value(serde_json::json!({
        "intensity": 1, "translucency": 0, "mode": "dark",
        "stops": [{"color": green, "x": 0.3, "y": 0.3}, {"color": green, "x": 0.7, "y": 0.7}]
    }))
    .expect("a theme");
    let profile = profile_of(&browser);
    browser.act(
        cx,
        Action::UpdateProfile {
            profile,
            patch: ProfilePatch {
                theme: Some(Some(Arc::new(theme))),
                ..ProfilePatch::default()
            },
        },
    );
    let tab = browser.new_tab(cx, "https://www.example.com/docs/page");
    browser.redraw(cx);
    edit_in_row(&browser, cx, &tab);
    let inks = |browser: &Browser, cx: &mut TestAppContext| {
        let (row, input) = browser.view(cx, |view| {
            (view.look.ink().p.text, view.panel.input.clone())
        });
        (row, input.read_with(cx, |input, _| input.style().text))
    };
    let (row, typed) = inks(&browser, cx);
    assert_eq!(typed, row);
    let green = typed;
    let plain = ProfilePatch {
        theme: Some(None),
        ..ProfilePatch::default()
    };
    let profile = profile_of(&browser);
    browser.act(
        cx,
        Action::UpdateProfile {
            profile,
            patch: plain,
        },
    );
    browser.redraw(cx);
    assert_eq!(phase(&browser, cx), Some(Phase::InlineEdit));
    let (row, typed) = inks(&browser, cx);
    assert_eq!(typed, row, "a new appearance reaches the field");
    assert_ne!(typed, green, "the appearance changed the ink");
}

#[gpui::test]
fn a_triple_click_in_the_command_bar_keeps_typed_text(cx: &mut TestAppContext) {
    let _clock = SteppedClock::start();
    let (browser, _) = compact_page(cx);
    browser.keys(cx, "cmd-l");
    browser.typed(cx, "half typed");
    browser.redraw(cx);
    crate::sidebar::motion_clock::advance(std::time::Duration::from_secs(1));
    browser.redraw(cx);
    let at = browser.drawn(cx, "command-field").center();
    let mut visual = browser.visual(cx);
    for click_count in 1..=3 {
        visual.simulate_event(gpui::MouseDownEvent {
            button: MouseButton::Left,
            position: at,
            modifiers: Modifiers::none(),
            click_count,
            first_mouse: false,
        });
        visual.simulate_event(gpui::MouseUpEvent {
            button: MouseButton::Left,
            position: at,
            modifiers: Modifiers::none(),
            click_count,
        });
    }
    visual.run_until_parked();
    assert!(panel_open(&browser, cx));
    assert!(!rename_open(&browser, cx));
    assert_eq!(field_text(&browser, cx), "half typed");
}

#[gpui::test]
fn a_third_press_in_the_row_keeps_typed_text(cx: &mut TestAppContext) {
    let (browser, tab) = compact_page(cx);
    edit_in_row(&browser, cx, &tab);
    browser.typed(cx, "half typed");
    browser.redraw(cx);
    browser.click(cx, "compact-field");
    assert!(!rename_open(&browser, cx));
    assert_eq!(phase(&browser, cx), Some(Phase::InlineEdit));
    assert_eq!(field_text(&browser, cx), "half typed");
}

#[gpui::test]
fn a_top_app_edited_in_its_bubble_stays_open_when_the_pointer_leaves(cx: &mut TestAppContext) {
    let _clock = SteppedClock::start();
    let (browser, app, _) = open_with_top_app(cx);
    for _ in 0..2 {
        browser.click(cx, tile_selector(&app));
        browser.settle_tiles(cx);
    }
    let leave = |browser: &Browser, cx: &mut TestAppContext| {
        let page = point(px(900.0), px(500.0));
        let mut visual = browser.visual(cx);
        visual.simulate_mouse_move(page, None, Modifiers::none());
        for _ in 0..20 {
            let step = std::time::Duration::from_millis(100);
            crate::sidebar::motion_clock::advance(step);
            cx.executor().advance_clock(step);
            cx.run_until_parked();
            browser.redraw(cx);
        }
    };
    assert_eq!(phase(&browser, cx), Some(Phase::Full));
    leave(&browser, cx);
    assert!(!bubble_open(&browser, cx));
    assert_eq!(phase(&browser, cx), None);
    for _ in 0..2 {
        browser.click(cx, tile_selector(&app));
        browser.settle_tiles(cx);
    }
    assert_eq!(phase(&browser, cx), Some(Phase::InlineEdit));
    leave(&browser, cx);
    assert!(bubble_open(&browser, cx));
    assert_eq!(phase(&browser, cx), Some(Phase::InlineEdit));
}

fn live_list(browser: &Browser, cx: &mut TestAppContext, ids: &[&str]) {
    use crate::sidebar::live_folders::rows;
    let items = ids
        .iter()
        .map(|id| rows::fixtures::pr(id, rows::Section::Authored, None))
        .collect();
    let status = rows::Status {
        state: rows::FetchState::Idle,
        last_fetch: Some(0),
        error: None,
    };
    browser.host.set_live_folder(
        rows::fixtures::folder(rows::FolderKind::PullRequests),
        rows::FolderData {
            items,
            status: Some(status),
            ..Default::default()
        },
    );
    cx.run_until_parked();
    browser.redraw(cx);
}

fn stray_live_tab(cx: &mut TestAppContext) -> (Browser, TabId) {
    let (browser, tab) = compact_page(cx);
    browser.act(
        cx,
        Action::SetTabLiveItem {
            tab: tab.clone(),
            live_item: Some(state::model::LiveItem {
                folder_id: "lf".into(),
                item_id: "mine".into(),
                completed: false,
            }),
            home: None,
        },
    );
    live_list(&browser, cx, &["other"]);
    assert_eq!(browser.active(), tab);
    assert!(browser.bounds(cx, tab_row_selector(&tab)).is_some());
    (browser, tab)
}

#[gpui::test]
fn a_tab_back_in_its_live_folder_ends_the_edit_and_leaves_no_row_behind(cx: &mut TestAppContext) {
    let ids: Vec<String> = (0..12).map(|n| format!("pr-{n}")).collect();
    let mut past_the_fold: Vec<&str> = ids.iter().map(String::as_str).collect();
    past_the_fold.push("mine");
    for list in [vec!["mine"], past_the_fold] {
        let _clock = SteppedClock::start();
        let (browser, tab) = stray_live_tab(cx);
        let place = |browser: &Browser| {
            crate::sidebar::compact_address::row_bounds(browser.window.as_str(), &tab)
        };
        assert!(place(&browser).is_some());
        edit_in_row(&browser, cx, &tab);
        browser.typed(cx, "half typed");
        live_list(&browser, cx, &list);
        assert_eq!(phase(&browser, cx), None);
        assert!(!field_focused(&browser, cx));
        assert_eq!(place(&browser), None);
    }
}

#[gpui::test]
fn an_open_live_folder_item_in_the_strip_shows_and_edits_its_address(cx: &mut TestAppContext) {
    let _clock = SteppedClock::start();
    let (browser, tab) = stray_live_tab(cx);
    browser.set_tab_layout(cx, TabLayout::Top);
    live_list(&browser, cx, &["mine"]);
    browser.settle_strip(cx);
    for shown in [Phase::Full, Phase::InlineEdit] {
        browser.click(cx, strip_tab_selector(&tab));
        browser.settle_strip(cx);
        assert_eq!(phase(&browser, cx), Some(shown));
    }
}

#[gpui::test]
fn copy_takes_the_address_a_peeking_strip_shows(cx: &mut TestAppContext) {
    use crate::sidebar::tab_strip::with_peek;
    let _clock = SteppedClock::start();
    let (browser, tab) = page_with_the_keyboard(cx);
    browser.set_tab_layout(cx, TabLayout::Top);
    browser.patch(cx, SettingsPatch::new().set("autoHideTabs", true));
    browser.update(cx, |view, _, _| view.snap_dock(0.0));
    browser.redraw(cx);
    let out = |browser: &Browser| with_peek(&browser.window, |peek| peek.out);
    let point_at = |browser: &Browser, cx: &mut TestAppContext, x: f32, y: f32| {
        let mut visual = browser.visual(cx);
        visual.simulate_mouse_move(point(px(x), px(y)), None, Modifiers::none());
        visual.run_until_parked();
    };
    point_at(&browser, cx, 200.0, 2.0);
    assert!(out(&browser));
    crate::sidebar::motion_clock::advance(std::time::Duration::from_secs(1));
    browser.settle_strip(cx);
    browser.click(cx, strip_tab_selector(&tab));
    assert_eq!(phase(&browser, cx), Some(Phase::Full));
    assert!(before_the_page(&browser, cx, "cmd-c"));
    assert_eq!(
        copied(cx).as_deref(),
        Some(browser.state().tabs[&tab].url.as_str())
    );
    point_at(&browser, cx, 500.0, 500.0);
    for _ in 0..20 {
        let step = std::time::Duration::from_millis(100);
        crate::sidebar::motion_clock::advance(step);
        cx.executor().advance_clock(step);
        cx.run_until_parked();
        browser.redraw(cx);
    }
    assert!(!out(&browser));
    assert!(!before_the_page(&browser, cx, "cmd-c"));
}

#[gpui::test]
fn a_draft_carried_into_the_command_bar_stays_with_its_tab_over_a_peek(cx: &mut TestAppContext) {
    let (browser, tab) = compact_page(cx);
    browser.open_peek(cx, "https://peek.example.com/", Some(tab.clone()));
    browser.redraw(cx);
    edit_in_row(&browser, cx, &tab);
    browser.typed(cx, "typed.example.org/path");
    browser.keys(cx, "cmd-l");
    assert!(panel_open(&browser, cx));
    browser.keys(cx, "enter");
    assert_eq!(
        navigations(&browser, &tab).last().map(String::as_str),
        Some("https://typed.example.org/path")
    );
}

#[gpui::test]
fn a_press_on_the_padding_of_an_edited_tab_keeps_typed_text(cx: &mut TestAppContext) {
    let _clock = SteppedClock::start();
    for top in [false, true] {
        let browser = if top {
            open_top_strip_compact(cx)
        } else {
            open_with_style(cx, "compact")
        };
        let tab = browser.new_tab(cx, "https://www.example.com/docs/page");
        let row = if top {
            strip_tab_selector(&tab)
        } else {
            tab_row_selector(&tab)
        };
        let settle = |cx: &mut TestAppContext| match top {
            true => browser.settle_strip(cx),
            false => browser.settle_rows(cx),
        };
        settle(cx);
        for _ in 0..2 {
            browser.click(cx, row);
            settle(cx);
        }
        browser.typed(cx, "half typed");
        browser.redraw(cx);
        let shown = browser.drawn(cx, row);
        browser.click_at(cx, point(shown.center().x, shown.top() + px(2.0)));
        assert_eq!(phase(&browser, cx), Some(Phase::InlineEdit), "top {top}");
        assert!(!rename_open(&browser, cx), "top {top}");
        assert_eq!(field_text(&browser, cx), "half typed", "top {top}");
    }
}

#[gpui::test]
fn the_address_position_stays_put_while_the_tab_shows_the_address(cx: &mut TestAppContext) {
    let (browser, _) = compact_page(cx);
    let before = browser.state().settings.address_bar;
    browser.update(cx, |view, window, cx| {
        view.run_command("toggleAddressBar", window, cx)
    });
    assert_eq!(browser.state().settings.address_bar, before);
}
