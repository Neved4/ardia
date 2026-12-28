use ardia_state::TabId;
use gpui::{AnyElement, IntoElement, ParentElement, SharedString, Styled, div, prelude::*};

use super::*;
use crate::sidebar::compact_row::CompactRow;

pub(super) fn split_chip(c: &Chrome, tabs: &[TabId], width: f32) -> AnyElement {
    let focused = tabs.iter().find(|t| c.is_active(t)).cloned();
    let active = focused.is_some();
    let surface = c.surface();
    let c = if active { &surface } else { c };
    let p = *c.p;
    let first = tabs.first().cloned().unwrap_or_else(|| TabId::new(""));
    let band_tab = focused.as_ref().unwrap_or(&first);
    let shown = c.state.tab(band_tab.as_str());
    let band = if active && !floating() {
        shown.and_then(|t| site_band(c, t))
    } else {
        None
    };
    let site = band.and(shown.map(|t| crate::content::toolbar::ink_for(c, Some(t))));
    let vertical = c
        .state
        .split_of(first.as_str())
        .is_some_and(|s| s.orientation == ardia_state::model::Orientation::Vertical);
    let visible = match focused.as_ref() {
        Some(active_id) => crate::sidebar::strip_layout::split_shown_tabs(tabs, active_id),
        None => tabs.iter().take(2).cloned().collect(),
    };
    let count = visible.len();
    let parts: Vec<AnyElement> = visible
        .iter()
        .enumerate()
        .filter_map(|(i, id)| {
            let tab = c.state.tab(id.as_str())?;
            let is_focused = c.is_active(id);
            let address = CompactRow::of(c, id);
            let renaming = c.renaming_tab(id) && c.state.compact_address_in(c.window.id.as_str());
            let marks = crate::sidebar::row_look::shown_marks(
                c.state,
                tab,
                is_focused,
                crate::sidebar::row_look::is_hovered(
                    &chip_hover_key(c.window.id.as_str()),
                    id.as_str(),
                ),
            );
            let color = marks.title_ink(match site {
                Some(s) if is_focused => s.text,
                Some(s) => s.secondary,
                None if is_focused => p.tab_selected_text,
                None => p.text_tab,
            });
            let part = div()
                .id(row_id("strip-split-part", id.as_str()))
                .flex_1()
                .min_w_0()
                .h_full()
                .flex()
                .items_center()
                .when(i == 0, |this| this.pl(px(CHIP_PAD_LEFT)))
                .when(i + 1 == count, |this| this.pr(px(CHIP_PAD_RIGHT)))
                .hit_outset(chip_hit_outset(i == 0, i + 1 == count))
                .children(address.probe(c, id))
                .when(i == 0, |this| {
                    this.child(div().flex_none().w(px(14.)).mr(px(space::XS)).child(icon(
                        if vertical {
                            Icon::SplitVertical
                        } else {
                            Icon::Split
                        },
                        11.,
                        site.map_or(p.text_secondary, |s| s.secondary),
                    )))
                })
                .when(i > 0, |this| {
                    this.child(
                        div()
                            .flex_none()
                            .mx(px(space::S))
                            .w(px(0.5))
                            .h(px(16.))
                            .bg(site.map_or(p.text_tertiary, |s| s.divider)),
                    )
                })
                .child({
                    let favicon = c.favicon(tab);
                    let lift = chip_favicon_lift(c, &favicon, active, band, None);
                    div()
                        .flex_none()
                        .relative()
                        .when(address.editing(), |icon| icon.size(px(FAVICON)))
                        .when(marks.icon_dimmed(), |this| {
                            this.opacity(marks.icon_opacity(&lift))
                        })
                        .when(!address.editing(), |this| {
                            this.children(row_look::favicon_chip(&lift, FAVICON))
                                .child(render_favicon(&favicon, FAVICON, c.p))
                        })
                })
                .child({
                    let label = div().flex_1().min_w_0().ml(px(CHIP_LABEL_GAP)).relative();
                    let label = if renaming {
                        label.child(c.rename_input.clone())
                    } else if address.editing() {
                        address.wash(c, label).child(c.panel_input.clone())
                    } else {
                        let text = address.text(&tab.url, tab_title(tab));
                        address
                            .wash(c, label)
                            .child(fade_label(text, color, type_size::small()))
                    };
                    label
                        .when(address.active() || renaming, |this| this.h(px(18.)))
                        .debug_selector({
                            let id = id.clone();
                            move || format!("strip-split-title:{id}")
                        })
                });
            Some(slots::split_part(
                c,
                id,
                press_handlers_in(c, tab, part, None, drag_payload(c, tab)).into_any_element(),
            ))
        })
        .collect();
    let now = crate::sidebar::motion_clock::now();
    let split_look = crate::sidebar::strip_drag::split_preview(&c.window.id, &first, width, now);
    let group_hold = crate::sidebar::strip_drag::group_preview(&c.window.id, &first, now);
    let paint_active = active
        && !focused.as_ref().is_some_and(|id| {
            crate::sidebar::active_indicator::strip_gliding_to(c.window.id.as_str(), id)
        });
    div()
        .id(SharedString::from(format!("strip-split:{first}")))
        .flex_none()
        .relative()
        .w(px(width))
        .h(px(STRIP_HEIGHT))
        .when(paint_active, |this| {
            this.child(selected_shape(c, width, band, None))
        })
        .child(
            item_row(
                c,
                SharedString::from(format!("strip-split-row:{first}")),
                !active,
                Some(0.0),
            )
            .hit_outset(chip_hit_outset(true, true))
            .when_some(split_look.as_ref(), |this, look| {
                this.opacity(1.0 - look.shown)
            })
            .children(parts),
        )
        .when_some(split_look.zip(shown), |this, (look, tab)| {
            this.child(strip_split_preview(c, tab, look, active))
        })
        .when_some(group_hold, |this, (shown, _)| {
            this.child(strip_group_drop_ring(c, shown))
        })
        .into_any_element()
}
