use gpui::{App, MouseDownEvent, Window};

use super::*;
use crate::msg::RenameTarget;
use crate::omnibox::CommandPanel;
use crate::omnibox::frame::compact_sidebar_dropdown_frame;
use crate::scale::points;
use crate::sidebar::compact_address::{Phase, row_bounds};

const LIST_ROWS: usize = 8;
pub(crate) const SELECTION_REACH: f32 = 6.0;
pub(crate) const INLINE_FONT: f32 = 12.0;

fn editing(c: &Chrome) -> bool {
    c.state.compact_address_in(c.window.id.as_str())
        && c.ui
            .compact_address
            .as_ref()
            .is_some_and(|address| address.phase != Phase::Full)
}

pub(super) fn beside_row(c: &Chrome) -> bool {
    editing(c) && c.layout.shown_sidebar().is_some()
}

pub(super) fn selection_reach(c: &Chrome) -> f32 {
    if beside_row(c) { SELECTION_REACH } else { 0.0 }
}

pub(super) fn row_anchor(c: &Chrome) -> Option<UrlAnchor> {
    if !editing(c) {
        return None;
    }
    let tab = &c.ui.compact_address.as_ref()?.tab;
    let bounds = row_bounds(c.window.id.as_str(), tab)?;
    let center_x = points(bounds.origin.x + bounds.size.width / 2.0);
    let center_y = points(bounds.origin.y + bounds.size.height / 2.0);
    let row_is_visible = [c.layout.strip, c.layout.sidebar, c.layout.peek]
        .into_iter()
        .flatten()
        .any(|visible| visible.contains(center_x, center_y));
    if !row_is_visible {
        return None;
    }
    Some(UrlAnchor {
        left: points(bounds.origin.x),
        top: points(bounds.origin.y),
        width: points(bounds.size.width),
    })
}

pub(super) fn row_frame(c: &Chrome, row: UrlAnchor, width: f32) -> Frame {
    let list = list_height(c, Variant::Dropdown, LIST_ROWS);
    compact_sidebar_dropdown_frame(
        row,
        c.layout.trailing,
        (width, c.layout.height),
        panel_height(c, Variant::Dropdown, list),
    )
}

pub(super) fn panel_press(
    c: &Chrome,
    panel: &CommandPanel,
    top: f32,
) -> impl Fn(&MouseDownEvent, &mut Window, &mut App) + 'static {
    let tab = c
        .active
        .filter(|tab| {
            editing(c)
                && panel.new_tab.is_none()
                && !ardia_state::pin_share::is_top_app(tab.as_ref())
        })
        .map(|tab| tab.id.clone());
    let emit = c.emit.clone();
    let field = px(top)..px(top + dropdown_field_row(c));
    move |event, window, cx| {
        cx.stop_propagation();
        let Some(tab) = tab.as_ref().filter(|_| field.contains(&event.position.y)) else {
            return;
        };
        let presses =
            crate::click_chain::down(&format!("compact-rename:{}", tab.as_str()), event, window);
        if presses >= 3 {
            emit.send(Msg::CloseOverlays, window, cx);
            let rename = Msg::Rename(Some(RenameTarget::Tab(tab.clone())));
            emit.send(rename, window, cx);
        }
    }
}
