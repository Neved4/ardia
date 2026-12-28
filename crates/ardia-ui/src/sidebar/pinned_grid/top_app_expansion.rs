use std::time::Duration;

use ardia_state::TabId;
use ardia_state::tabs::Tab;
use ardia_theme::layout::sidebar;
use ardia_theme::motion::CubicBezier;
use gpui::{
    Animation, AnimationExt, AnyElement, Div, IntoElement, ParentElement, SharedString, Stateful,
    Styled, prelude::*,
};

use super::{GridFit, cell_head};
use crate::msg::Msg;
use crate::primitives::glass_states::GLASS_CONTROL_GROUP;
use crate::primitives::tokens::space;
use crate::scale::px;
use crate::sidebar::compact_address::{CompactAddressMsg, Phase, phase_of};
use crate::sidebar::compact_row::CompactRow;
use crate::sidebar::folders::TileCell;
use crate::sidebar::row_look;
use crate::window::chrome::Chrome;

const OPENS_IN: Duration = Duration::from_millis(210);
const CLOSES_IN: Duration = Duration::from_millis(140);

#[derive(Clone, Copy)]
pub(super) struct TopAppExpansion {
    open: bool,
    epoch: u64,
    grid_width: f32,
    tile_left: f32,
}

fn eased(open: bool) -> Animation {
    Animation::new(if open { OPENS_IN } else { CLOSES_IN })
        .with_easing(|t: f32| CubicBezier::EMIL_EASE_OUT.ease(f64::from(t)) as f32)
}

fn between(open: bool, closed: f32, opened: f32) -> impl Fn(f32) -> f32 {
    let (from, to) = if open {
        (closed, opened)
    } else {
        (opened, closed)
    };
    move |t| from + (to - from) * t
}

impl TopAppExpansion {
    pub(super) fn dress(self, c: &Chrome, tab: &Tab, tile: Stateful<Div>) -> Stateful<Div> {
        let emit = c.emit.clone();
        let hovered_tab = tab.id.clone();
        let address = CompactRow::of(c, &tab.id);
        tile.when(address.glassy(), |tile| tile.group(GLASS_CONTROL_GROUP))
            .children(address.glass(c))
            .px(px(space::L))
            .justify_start()
            .overflow_hidden()
            .when(self.open, |tile| {
                tile.on_hover(move |hovered, window, cx| {
                    let msg = CompactAddressMsg::HoverTopApp {
                        tab: hovered_tab.clone(),
                        epoch: self.epoch,
                        hovered: *hovered,
                    };
                    emit.send(Msg::CompactAddress(msg), window, cx);
                })
            })
    }

    pub(super) fn resize(self, tile: Stateful<Div>, tab: &Tab, tile_width: f32) -> AnyElement {
        let tile_height = sidebar::pinned_tile_height();
        let field_height = crate::window::layout::ARC_FIELD_ROW;
        let left = between(self.open, 0.0, -self.tile_left);
        let top = between(self.open, 0.0, (tile_height - field_height) / 2.0);
        let width = between(self.open, tile_width, self.grid_width);
        let height = between(self.open, tile_height, field_height);
        let radius = between(
            self.open,
            sidebar::PINNED_TILE_RADIUS,
            row_look::chrome_radius(),
        );
        let id = SharedString::from(format!("top-app-tile-expand:{}:{}", self.open, tab.id));
        tile.with_animation(id, eased(self.open), move |tile, t| {
            tile.left(px(left(t)))
                .mt(px(top(t)))
                .w(px(width(t)))
                .h(px(height(t)))
                .rounded(px(radius(t)))
        })
        .into_any_element()
    }
}

pub(super) struct ExpandedRow {
    tab: TabId,
    index: usize,
    open: bool,
    epoch: u64,
}

impl ExpandedRow {
    pub(super) fn of(c: &Chrome, cells: &[&TileCell]) -> Option<ExpandedRow> {
        let (tab, open, epoch) = c.ui.top_app_expansion.as_ref()?;
        if !CompactRow::of(c, tab).active() {
            return None;
        }
        let index = cells.iter().position(|cell| cell_head(cell) == Some(tab))?;
        Some(ExpandedRow {
            tab: tab.clone(),
            index,
            open: *open,
            epoch: *epoch,
        })
    }

    pub(super) fn holds(&self, index: usize, fit: GridFit) -> bool {
        index / fit.columns == self.index / fit.columns
    }

    pub(super) fn expansion_of(
        &self,
        cell: &TileCell,
        index: usize,
        fit: GridFit,
        grid_width: f32,
    ) -> Option<TopAppExpansion> {
        (cell_head(cell) == Some(&self.tab)).then(|| TopAppExpansion {
            open: self.open,
            epoch: self.epoch,
            grid_width,
            tile_left: (index % fit.columns) as f32 * fit.gap,
        })
    }

    pub(super) fn resize_cell(
        &self,
        cell: Div,
        index: usize,
        expansion: Option<TopAppExpansion>,
        (tile_width, grid_width): (f32, f32),
    ) -> AnyElement {
        let id = SharedString::from(format!("top-app-lane-cell:{}:{index}", self.open));
        let expands = expansion.is_some();
        let opened = if expands { grid_width } else { 0.0 };
        let width = between(self.open, tile_width, opened);
        let presence = between(self.open, 1.0, if expands { 1.0 } else { 0.0 });
        cell.when(!expands, |cell| cell.overflow_hidden())
            .with_animation(id, eased(self.open), move |cell, t| {
                cell.w(px(width(t))).opacity(presence(t))
            })
            .into_any_element()
    }
}

pub(super) fn cell_bits(c: &Chrome, cell: &TileCell, expansion: Option<TopAppExpansion>) -> u64 {
    let Some(tab) = cell_head(cell) else {
        return 0;
    };
    let phase = match phase_of(c.ui.compact_address.as_ref(), tab) {
        None => 0,
        Some(Phase::Full) => 1,
        Some(Phase::Edit) => 2,
        Some(Phase::InlineEdit) => 3u64,
    };
    let grown = expansion.map_or(0, |it| u64::from(it.open) ^ it.epoch.rotate_left(11));
    u64::from(CompactRow::of(c, tab).active()) ^ (phase << 1) ^ grown.rotate_left(4)
}
