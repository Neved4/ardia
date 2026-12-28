use super::*;

pub fn url_anchor(c: &Chrome) -> UrlAnchor {
    let card = c.layout.card;
    let row = &toolbar::themed_row(c.state.settings.compact_toolbar);
    let sidebar_toggle =
        c.layout.layout != EffectiveLayout::TopStrip && c.window.kind.shows_sidebar();
    let active = c.active.map(|t| &t.id);
    let feed =
        crate::content::toolbar_extensions::feed_from_host(c.host.as_ref(), &c.window.id, active);
    let casting = active.is_some_and(|tab| feed.casting.contains(tab));
    let corner_room = crate::window::caption_buttons::toolbar_corner_room(
        c.layout,
        crate::window::caption_buttons::platform(),
        card.w,
    );
    let field_floor = crate::content::toolbar::ToolbarFieldFloor::of(
        c,
        crate::content::toolbar::shows_incognito_badge_for_active(c),
    );
    let mut plan = crate::content::toolbar::plan(
        row,
        (card.w - corner_room).max(0.0),
        c.layout.frame.radius,
        sidebar_toggle,
        casting,
        feed.actions_of(&c.window.profile_id).len(),
        field_floor,
    );
    if chrome_slots::any() && active.is_none_or(|id| c.state.split_of(id.as_str()).is_none()) {
        plan.reserve_plugins(c, c.active.map(|tab| tab.as_ref()));
    }
    UrlAnchor {
        left: card.x + plan.field_left,
        top: card.y,
        width: plan.field_width,
    }
}

pub fn url_field_shape(c: &Chrome) -> Option<(Rect, f32)> {
    let anchor = url_anchor(c);
    let row = &toolbar::themed_row(c.state.settings.compact_toolbar);
    (anchor.width > 0.0).then(|| {
        (
            Rect::new(
                anchor.left,
                anchor.top + toolbar::url_field_top(row),
                anchor.width,
                row.field,
            ),
            row.field_radius,
        )
    })
}

pub fn sidebar_field_anchor(c: &Chrome) -> Option<UrlAnchor> {
    if ardia_theme::theme_look::hides("addressField")
        || ardia_theme::theme_look::address_field_bottom()
    {
        return None;
    }
    let shown = c.layout.shown_sidebar()?;
    Some(UrlAnchor {
        left: shown.x + sidebar::INSET,
        top: shown.y + c.layout.first_row_top - ARC_FIELD_GAP - ARC_FIELD_ROW,
        width: (shown.w - 2.0 * sidebar::INSET).max(0.0),
    })
}

pub fn dropdown_anchor(c: &Chrome) -> Option<UrlAnchor> {
    if c.window.kind == WindowKind::LittleArdia {
        return Some(crate::little_ardia::field_anchor(c));
    }
    if c.state.compact_address_in(c.window.id.as_str()) {
        return compact::row_anchor(c);
    }
    sidebar_field_anchor(c)
}
