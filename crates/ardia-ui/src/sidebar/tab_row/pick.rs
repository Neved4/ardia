use ardia_state::tabs::Tab;
use gpui::{App, ClickEvent, MouseDownEvent, Window};

use crate::msg::{Msg, RenameTarget};
use crate::sidebar::compact_row::{CompactPress, RowKind};
use crate::sidebar::hover_card;
use crate::window::chrome::Chrome;

pub(crate) fn plain_press(event: &MouseDownEvent, clicks: usize) -> bool {
    let m = event.modifiers;
    clicks < 2 && !m.platform && !m.control && !m.shift && !m.alt
}

pub(crate) fn pick_on_click(
    c: &Chrome,
    tab: &Tab,
) -> impl Fn(&ClickEvent, &mut Window, &mut App) + 'static {
    let emit = c.emit.clone();
    let id = tab.id.clone();
    let compact = CompactPress::on(c, &tab.id, RowKind::Titled);
    let target = crate::click_chain::tab_target(tab);
    move |event, window, cx| {
        if let ClickEvent::Mouse(click) = event {
            let held = click.down.modifiers;
            if compact.takes(held) {
                compact.send(held, &emit, window, cx);
                return;
            }
            let clicks = crate::click_chain::click(&target, event, window);
            if !plain_press(&click.down, clicks) {
                return;
            }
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
    }
}

pub(super) fn pick(
    c: &Chrome,
    tab: &Tab,
    defer_pick: bool,
) -> impl Fn(&MouseDownEvent, &mut Window, &mut App) + 'static {
    let emit = c.emit.clone();
    let id = tab.id.clone();
    let key = c.window.id.as_str().to_owned();
    let was_active = c.is_active(&tab.id);
    let compact = CompactPress::on(c, &tab.id, RowKind::Titled);
    let target = crate::click_chain::tab_target(tab);
    move |event, window, cx| {
        hover_card::dismiss(&key, window, cx);
        let clicks = crate::click_chain::down(&target, event, window);
        let deferred = defer_pick && plain_press(event, clicks);
        let toggle = event.modifiers.platform || event.modifiers.control;
        crate::press_telemetry::note_press_started(
            id.as_str(),
            !deferred && clicks < 2 && !toggle && !event.modifiers.shift && !was_active,
            window.is_window_active(),
        );
        if deferred {
            return;
        }
        if compact.takes(event.modifiers) {
            if !defer_pick {
                compact.send(event.modifiers, &emit, window, cx);
            }
            return;
        }
        if clicks == 2 {
            emit.send(Msg::Rename(Some(RenameTarget::Tab(id.clone()))), window, cx);
            return;
        }
        if event.modifiers.alt
            && event.modifiers.shift
            && !crate::keybindings::primary_held(&event.modifiers)
        {
            emit.send(Msg::PickTabIntoGroup(id.clone()), window, cx);
            return;
        }
        emit.send(
            Msg::PickTab {
                tab: id.clone(),
                toggle,
                range: event.modifiers.shift,
            },
            window,
            cx,
        );
    }
}
