use ardia_state::tabs::Tab;
use gpui::accesskit::Action;
use gpui::{Div, Modifiers, Stateful, prelude::*};

use crate::msg::Msg;
use crate::primitives::a11y::Accessible;
use crate::sidebar::compact_row::{CompactPress, RowKind};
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
    row.a11y_tab(title, c.is_active(&tab.id))
        .on_a11y_action(Action::Click, move |_, window, cx| {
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
        })
}
