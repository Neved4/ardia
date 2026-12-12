use ardia_theme::tokens::space;
use gpui::{AnyElement, FontWeight, ParentElement, SharedString, Styled, div, prelude::*};

use super::{BUTTON_HEIGHT, Click, DISABLED_OPACITY, Ink, PRESS_SCALE, glass_fill};
use crate::primitives::a11y::Accessible;
use crate::primitives::icons::{Icon, icon};
use crate::scale::px;

pub fn primary_button(
    id: impl Into<SharedString>,
    title: impl Into<SharedString>,
    arrow: bool,
    disabled: bool,
    ink: &Ink,
    on_click: Click,
) -> AnyElement {
    let ink = *ink;
    let id: SharedString = id.into();
    let title: SharedString = title.into();
    let selector = id.to_string();
    div()
        .id(id)
        .a11y_button(title.clone())
        .aria_disabled(disabled)
        .debug_selector(move || selector)
        .h(px(BUTTON_HEIGHT))
        .px(px(space::XXL))
        .rounded(px(BUTTON_HEIGHT / 2.))
        .flex()
        .flex_row()
        .items_center()
        .justify_center()
        .gap(px(space::S))
        .relative()
        .bg(ink.primary)
        .when(disabled, |this| this.opacity(DISABLED_OPACITY))
        .when(!disabled, |this| {
            this.cursor_pointer()
                .hover(move |s| s.bg(ink.primary_hover))
                .active(|s| s.scale(PRESS_SCALE))
                .on_click(on_click)
        })
        .text_size(px(crate::primitives::tokens::type_size::body()))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(ink.primary_text)
        .child(title)
        .when(arrow, |this| {
            this.child(icon(Icon::ArrowRight, 11., ink.primary_text))
        })
        .into_any_element()
}

pub fn secondary_button(
    id: impl Into<SharedString>,
    title: impl Into<SharedString>,
    filled: bool,
    ink: &Ink,
    on_click: Click,
) -> AnyElement {
    secondary_button_with_padding(id, title, filled, space::XL, ink, on_click)
}

pub fn compact_secondary_button(
    id: impl Into<SharedString>,
    title: impl Into<SharedString>,
    filled: bool,
    ink: &Ink,
    on_click: Click,
) -> AnyElement {
    secondary_button_with_padding(id, title, filled, space::M, ink, on_click)
}

fn secondary_button_with_padding(
    id: impl Into<SharedString>,
    title: impl Into<SharedString>,
    filled: bool,
    padding: f32,
    ink: &Ink,
    on_click: Click,
) -> AnyElement {
    let ink = *ink;
    let id: SharedString = id.into();
    let title: SharedString = title.into();
    let selector = id.to_string();
    div()
        .id(id)
        .a11y_button(title.clone())
        .debug_selector(move || selector)
        .h(px(BUTTON_HEIGHT))
        .px(px(padding))
        .rounded(px(BUTTON_HEIGHT / 2.))
        .flex()
        .items_center()
        .justify_center()
        .cursor_pointer()
        .relative()
        .when(ink.glass, |this| {
            this.child(glass_fill(BUTTON_HEIGHT / 2., None))
                .hover(move |s| s.bg(ink.outlined_hover))
        })
        .when(filled && !ink.glass, |this| {
            this.bg(ink.button).hover(move |s| s.bg(ink.button_hover))
        })
        .when(!filled && !ink.glass, |this| {
            this.border(px(1.))
                .border_color(ink.no_thanks_border)
                .hover(move |s| s.bg(ink.outlined_hover))
        })
        .text_size(px(crate::primitives::tokens::type_size::body()))
        .font_weight(FontWeight::MEDIUM)
        .text_color(if filled {
            ink.button_text
        } else {
            ink.no_thanks_text
        })
        .active(|s| s.scale(PRESS_SCALE))
        .on_click(on_click)
        .child(title)
        .into_any_element()
}
