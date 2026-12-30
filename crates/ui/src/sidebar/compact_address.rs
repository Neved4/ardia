use std::cell::RefCell;
use std::collections::HashMap;

use gpui::{AnyElement, Bounds, IntoElement, Pixels, SharedString, Styled, canvas};
use state::model::EffectiveLayout;
use state::omnibox::readable::readable_url;
use state::tabs::{Tab, url_host};
use state::{BrowserState, TabId};

use crate::content::toolbar::{is_new_tab_page, shows_extension_new_tab_page};
use crate::scale::points;
use crate::window::layout::ChromeLayout;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    Full,
    Edit,
    InlineEdit,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CompactAddressMsg {
    Press(TabId),
    PressTopApp(TabId),
    PressIcon,
    PressEdited,
    HoverTopApp {
        tab: TabId,
        epoch: u64,
        hovered: bool,
    },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CompactAddress {
    pub tab: TabId,
    pub phase: Phase,
}

thread_local! {
    static ROW_BOUNDS: RefCell<HashMap<String, (TabId, Bounds<Pixels>)>> =
        RefCell::new(HashMap::new());
}

pub fn row_tab(state: &BrowserState, window: &str) -> Option<TabId> {
    state
        .compact_address_in(window)
        .then(|| state.active_tab(window))
        .flatten()
        .filter(|tab| !is_new_tab_page(Some(tab)))
        .map(|tab| tab.id.clone())
}

pub fn has_address(tab: &Tab, extension_home: Option<&str>) -> bool {
    !tab.url.is_empty()
        && !is_new_tab_page(Some(tab))
        && !shows_extension_new_tab_page(Some(tab), extension_home)
}

pub fn sidebar_holds_address(state: &BrowserState, window: &str) -> bool {
    match state.effective_layout(window) {
        EffectiveLayout::FieldSidebar => true,
        EffectiveLayout::Sidebar => state.compact_address_in(window),
        EffectiveLayout::TopStrip => false,
    }
}

pub fn after_press(current: Option<&CompactAddress>, tab: &TabId) -> Option<CompactAddress> {
    let phase = if current.is_some_and(|state| &state.tab == tab && state.phase == Phase::Full) {
        Phase::InlineEdit
    } else {
        Phase::Full
    };
    Some(CompactAddress {
        tab: tab.clone(),
        phase,
    })
}

pub fn reconcile(
    current: Option<CompactAddress>,
    active: Option<&TabId>,
    compact: bool,
) -> Option<CompactAddress> {
    current.filter(|state| compact && active == Some(&state.tab))
}

pub fn phase_of(current: Option<&CompactAddress>, tab: &TabId) -> Option<Phase> {
    current
        .filter(|state| &state.tab == tab)
        .map(|state| state.phase)
}

pub fn shown_text(phase: Option<Phase>, url: &str, title: SharedString) -> Option<SharedString> {
    match phase {
        Some(Phase::Full) => Some(SharedString::from(readable_url(url))),
        Some(Phase::Edit | Phase::InlineEdit) => None,
        None => match url_host(url) {
            host if host.is_empty() => Some(title),
            host => Some(SharedString::from(host)),
        },
    }
}

pub fn record_row(window: &str, tab: &TabId, bounds: Bounds<Pixels>) {
    ROW_BOUNDS.with(|map| {
        map.borrow_mut()
            .insert(window.to_owned(), (tab.clone(), bounds));
    });
}

pub fn row_bounds(window: &str, tab: &TabId) -> Option<Bounds<Pixels>> {
    ROW_BOUNDS.with(|map| {
        map.borrow()
            .get(window)
            .filter(|(painted, _)| painted == tab)
            .map(|(_, bounds)| *bounds)
    })
}

pub fn shown_row(layout: &ChromeLayout, window: &str, tab: &TabId) -> Option<Bounds<Pixels>> {
    let bounds = row_bounds(window, tab)?;
    let center = bounds.center();
    [layout.strip, layout.sidebar, layout.peek]
        .into_iter()
        .flatten()
        .any(|visible| visible.contains(points(center.x), points(center.y)))
        .then_some(bounds)
}

pub fn forget_row(window: &str, tab: &TabId) {
    if row_bounds(window, tab).is_some() {
        forget_window(window);
    }
}

pub fn forget_window(window: &str) {
    ROW_BOUNDS.with(|map| map.borrow_mut().remove(window));
}

pub fn row_probe(window: String, tab: TabId) -> AnyElement {
    canvas(
        move |bounds, window_shown, _| {
            let shown = bounds.intersect(&window_shown.content_mask().bounds);
            if shown.is_empty() {
                forget_row(&window, &tab);
            } else {
                record_row(&window, &tab, shown);
            }
        },
        |_, _, _, _| {},
    )
    .absolute()
    .inset_0()
    .into_any_element()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tab(id: &str) -> TabId {
        TabId::from(id)
    }

    #[test]
    fn a_press_shows_the_full_url_and_the_next_press_enters_editing() {
        let full = after_press(None, &tab("a")).expect("press shows the full address");
        assert_eq!(full.phase, Phase::Full);
        let edit = after_press(Some(&full), &tab("a")).expect("second press enters inline editing");
        assert_eq!(edit.phase, Phase::InlineEdit);
    }

    #[test]
    fn a_press_from_the_command_bar_edit_phase_shows_the_full_pill_first() {
        let command_bar = CompactAddress {
            tab: tab("a"),
            phase: Phase::Edit,
        };
        let full = after_press(Some(&command_bar), &tab("a"))
            .expect("command bar editing is not the expanded pill");
        assert_eq!(full.phase, Phase::Full);
    }

    #[test]
    fn a_press_on_another_row_starts_with_the_full_url() {
        let edit = CompactAddress {
            tab: tab("a"),
            phase: Phase::Edit,
        };
        let other = after_press(Some(&edit), &tab("b")).expect("other row starts at full");
        assert_eq!(other.tab, tab("b"));
        assert_eq!(other.phase, Phase::Full);
    }

    #[test]
    fn switching_tabs_or_leaving_compact_returns_the_row_to_host() {
        let full = CompactAddress {
            tab: tab("a"),
            phase: Phase::Full,
        };
        assert_eq!(
            reconcile(Some(full.clone()), Some(&tab("a")), true),
            Some(full.clone())
        );
        assert_eq!(reconcile(Some(full.clone()), Some(&tab("b")), true), None);
        assert_eq!(reconcile(Some(full), Some(&tab("a")), false), None);
        assert_eq!(reconcile(None, Some(&tab("a")), true), None);
    }

    #[test]
    fn shown_text_is_the_host_or_full_url_and_hidden_while_editing() {
        let url = "https://www.example.com/docs/page";
        assert_eq!(
            shown_text(None, url, SharedString::from("Title")),
            Some(SharedString::from("example.com"))
        );
        assert_eq!(
            shown_text(None, "", SharedString::from("Title")),
            Some(SharedString::from("Title"))
        );
        assert_eq!(
            shown_text(Some(Phase::Full), url, SharedString::from("Title")),
            Some(SharedString::from(url))
        );
        assert_eq!(
            shown_text(Some(Phase::Edit), url, SharedString::from("Title")),
            None
        );
    }

    #[test]
    fn phase_is_only_reported_for_the_tab_it_belongs_to() {
        let edit = CompactAddress {
            tab: tab("a"),
            phase: Phase::Full,
        };
        assert_eq!(phase_of(Some(&edit), &tab("a")), Some(Phase::Full));
        assert_eq!(phase_of(Some(&edit), &tab("b")), None);
        assert_eq!(phase_of(None, &tab("a")), None);
    }

    #[test]
    fn row_bounds_belong_to_the_tab_that_painted_them() {
        let bounds = Bounds::new(
            gpui::point(gpui::px(1.), gpui::px(2.)),
            gpui::size(gpui::px(3.), gpui::px(4.)),
        );
        record_row("bounds-window", &tab("a"), bounds);
        assert_eq!(row_bounds("bounds-window", &tab("a")), Some(bounds));
        assert_eq!(row_bounds("bounds-window", &tab("b")), None);
        forget_window("bounds-window");
        assert_eq!(row_bounds("bounds-window", &tab("a")), None);
    }
}
