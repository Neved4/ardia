use super::*;

const PAGE_LINES: [f32; 5] = [0.9, 0.75, 0.85, 0.6, 0.8];
const PAGE_PAD: f32 = 6.0;
const BELOW_TOOLBAR: f32 = 22.0;

pub fn address_style(p: &Palette, compact: bool) -> AnyElement {
    let look = Look::settings(p);
    let text = div()
        .absolute()
        .size_full()
        .flex()
        .flex_col()
        .gap(px(GAP))
        .px(px(PAGE_PAD))
        .pt(px(if compact { PAGE_PAD } else { BELOW_TOOLBAR }))
        .children(
            PAGE_LINES
                .into_iter()
                .map(move |width| line(width, look.bar)),
        )
        .into_any_element();
    let window = MiniWindow::new(Layout::Side, look, LARGE).bars(&SHORT_TAB_ROWS);
    let window = if compact {
        window.accent(1)
    } else {
        window.field(Field::Toolbar, true)
    };
    window.overlay(text).render()
}
