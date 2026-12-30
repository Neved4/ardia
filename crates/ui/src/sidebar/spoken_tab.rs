use gpui::accesskit::Action;
use gpui::{Div, Modifiers, Stateful, prelude::*};
use state::tabs::Tab;

use crate::msg::Msg;
use crate::primitives::a11y::Accessible;
use crate::sidebar::compact_row::{CompactPress, CompactRow, RowKind};
use crate::window::chrome::Chrome;

pub(crate) fn spoken_tab(
    row: Stateful<Div>,
    c: &Chrome,
    tab: &Tab,
    kind: RowKind,
) -> Stateful<Div> {
    let emit = c.emit.clone();
    let id = tab.id.clone();
    let compact = CompactPress::on(c, &tab.id, kind);
    let title = crate::sidebar::tab_row::shown_title(c, tab);
    let spoken = CompactRow::of(c, &tab.id).spoken(&tab.url, title.into());
    row.a11y_tab(spoken, c.is_active(&tab.id)).on_a11y_action(
        Action::Click,
        move |_, window, cx| {
            let held = Modifiers::none();
            if compact.takes(held) {
                compact.send(held, &emit, window, cx);
                return;
            }
            emit.send(
                Msg::PickTab {
                    tab: id.clone(),
                    toggle: false,
                    range: false,
                },
                window,
                cx,
            );
        },
    )
}
