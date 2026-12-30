use gpui::{
    AnyElement, App, Div, FontWeight, InteractiveElement, IntoElement, Modifiers, ParentElement,
    SharedString, Styled, Window, div,
};
use state::TabId;
use state::tabs::Tab;

use crate::msg::{Emit, Msg};
use crate::primitives::fade_label::fade_label;
use crate::primitives::glass_states::{GlassBacking, GlassStates, stateful_glass};
use crate::primitives::tokens::opacity;
use crate::scale::px;
use crate::sidebar::compact_address::{self, CompactAddressMsg, Phase};
use crate::sidebar::row_look;
use crate::window::chrome::Chrome;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct CompactRow {
    active: bool,
    addressed: bool,
    glass: bool,
    phase: Option<Phase>,
}

impl CompactRow {
    pub(crate) fn of(c: &Chrome, tab: &TabId) -> CompactRow {
        let row = CompactRow::untitled(c, tab);
        let home = row
            .active
            .then(|| c.host.extension_new_tab_page(&c.window.id, tab))
            .flatten();
        let shown = c.active.filter(|_| row.active);
        CompactRow {
            addressed: shown.is_some_and(|tab| compact_address::has_address(tab, home.as_deref())),
            ..row
        }
    }

    fn untitled(c: &Chrome, tab: &TabId) -> CompactRow {
        let active = c.is_active(tab) && c.state.compact_address_in(c.window.id.as_str());
        CompactRow {
            active,
            addressed: false,
            glass: active && c.look.glass,
            phase: compact_address::phase_of(c.ui.compact_address.as_ref(), tab).filter(|_| active),
        }
    }

    pub(crate) fn active(self) -> bool {
        self.active
    }

    pub(crate) fn glassy(self) -> bool {
        self.glass
    }

    pub(crate) fn editing(self) -> bool {
        self.phase == Some(Phase::InlineEdit)
    }

    pub(crate) fn glass(self, c: &Chrome) -> Option<AnyElement> {
        self.glass
            .then(|| address_field_glass(c, GlassStates::HOVER_ONLY).into_any_element())
    }

    pub(crate) fn probe(self, c: &Chrome, tab: &TabId) -> Option<AnyElement> {
        self.active
            .then(|| compact_address::row_probe(c.window.id.as_str().to_owned(), tab.clone()))
    }

    pub(crate) fn text(self, url: &str, title: SharedString) -> SharedString {
        if self.addressed {
            compact_address::shown_text(self.phase, url, title).unwrap_or_default()
        } else {
            title
        }
    }

    pub(crate) fn spoken(self, url: &str, title: SharedString) -> SharedString {
        let shown = self.text(url, title.clone());
        if shown.is_empty() || shown == title {
            title
        } else {
            SharedString::from(format!("{title}, {shown}"))
        }
    }

    fn washed(self) -> bool {
        self.phase == Some(Phase::Full)
    }

    pub(crate) fn wash(self, c: &Chrome, label: Div) -> Div {
        if self.washed() {
            label
                .rounded(px(row_look::chrome_radius()))
                .bg(c.p.text.opacity(opacity::TINT_WASH))
        } else {
            label
        }
    }

    pub(crate) fn title(self, c: &Chrome, tab: &Tab, title: SharedString) -> Option<AnyElement> {
        if !self.active {
            return None;
        }
        let height = c.points(if row_look::quiet(c) { 17. } else { 18. });
        let label = div().flex_1().min_w_0();
        if self.editing() {
            return Some(
                label
                    .h(px(height))
                    .debug_selector(|| "compact-field".into())
                    .child(c.panel_input.clone())
                    .into_any_element(),
            );
        }
        let text = fade_label(
            self.text(&tab.url, title),
            row_look::title_color(c, true),
            row_look::title_size(c),
        )
        .weight(FontWeight::NORMAL)
        .line_height(height);
        Some(self.wash(c, label).child(text).into_any_element())
    }
}

pub(crate) fn address_field_glass(c: &Chrome, states: GlassStates) -> impl IntoElement {
    stateful_glass(
        c.look,
        row_look::chrome_radius(),
        states,
        GlassBacking::Native,
    )
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum RowKind {
    Titled,
    IconOnly,
    TopApp,
}

#[derive(Clone, Debug)]
pub(crate) struct CompactPress {
    tab: TabId,
    kind: RowKind,
    row: CompactRow,
    frozen: bool,
    renaming: bool,
}

impl CompactPress {
    pub(crate) fn on(c: &Chrome, tab: &TabId, kind: RowKind) -> CompactPress {
        CompactPress {
            tab: tab.clone(),
            kind,
            row: CompactRow::untitled(c, tab),
            frozen: c.active.is_some_and(|active| {
                active.id == *tab && crate::window::frozen_page::is_frozen(active)
            }),
            renaming: kind != RowKind::TopApp && c.renaming_tab(tab),
        }
    }

    pub(crate) fn takes(&self, held: Modifiers) -> bool {
        self.row.active && !self.frozen && !held.platform && !held.control && !held.alt
    }

    pub(crate) fn send(&self, held: Modifiers, emit: &Emit, window: &mut Window, cx: &mut App) {
        if let Some(msg) = self.answer(held.shift) {
            emit.send(msg, window, cx);
        }
    }

    fn answer(&self, shift: bool) -> Option<Msg> {
        if self.renaming {
            return None;
        }
        if shift {
            return Some(Msg::OpenCommandPanel {
                new_tab: false,
                text: None,
            });
        }
        let tab = self.tab.clone();
        Some(match self.kind {
            RowKind::IconOnly => Msg::CompactAddress(CompactAddressMsg::PressIcon),
            RowKind::TopApp => Msg::CompactAddress(CompactAddressMsg::PressTopApp(tab)),
            _ if self.row.editing() => Msg::CompactAddress(CompactAddressMsg::PressEdited),
            RowKind::Titled => Msg::CompactAddress(CompactAddressMsg::Press(tab)),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_full_address_wears_the_wash_so_editing_shows_one_selection() {
        let row = |phase| CompactRow {
            active: true,
            addressed: true,
            glass: false,
            phase,
        };
        assert!(row(Some(Phase::Full)).washed());
        for phase in [None, Some(Phase::InlineEdit), Some(Phase::Edit)] {
            assert!(!row(phase).washed(), "{phase:?}");
        }
    }
}
