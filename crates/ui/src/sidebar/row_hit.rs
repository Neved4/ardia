use gpui::{Edges, InteractiveElement, Pixels, Styled};
use theme::layout::sidebar;

use crate::scale::px;

pub(super) fn row_height<E: InteractiveElement + Styled>(row: E) -> E {
    row.h(px(sidebar::row_height())).hit_outset(row_reach())
}

pub(crate) fn row_reach() -> Edges<Pixels> {
    let half_gap = px(sidebar::row_gap() / 2.0);
    Edges {
        top: half_gap,
        bottom: half_gap,
        left: Pixels::ZERO,
        right: Pixels::ZERO,
    }
}
