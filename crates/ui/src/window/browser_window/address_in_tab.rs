use std::sync::Arc;
use std::time::Duration;

use gpui::{
    App, ClipboardItem, Context, Edges, Focusable, KeyDownEvent, Keystroke, MouseDownEvent,
    MouseUpEvent, Pixels, Point, Subscription, Window,
};
use state::model::EffectiveLayout;
use state::tabs::Tab;
use state::{Action, TabId};

use super::BrowserWindowView;
use crate::keybindings::Dismiss;
use crate::msg::{Msg, RenameTarget};
use crate::omnibox::frame::Variant;
use crate::omnibox::view::{INLINE_FONT, SELECTION_REACH, field_style};
use crate::primitives::text_input::{InputEvent, InputStyle};
use crate::scale::px;
use crate::sidebar::compact_address::{self, CompactAddress, CompactAddressMsg, Phase};
use crate::sidebar::row_hit::row_reach;
use crate::sidebar::strip_layout::GAP;
use crate::window::layout::ChromeLayout;

const CLOSES_AFTER_LEAVING: Duration = Duration::from_millis(180);
const GONE_AFTER_CLOSING: Duration = Duration::from_millis(170);

pub(super) fn keys_before_page(
    window: &Window,
    cx: &mut Context<BrowserWindowView>,
) -> Subscription {
    let me = window.window_handle().window_id();
    let view = cx.entity().downgrade();
    cx.take_keys_before_native_views(move |event, window, cx| {
        window.window_handle().window_id() == me
            && view
                .update(cx, |view, cx| {
                    view.copies_shown_address(&event.keystroke, window, cx)
                        || view.escapes_shown_address(&event.keystroke, window, cx)
                        || view.gives_page_the_keys(&event.keystroke, window, cx)
                })
                .unwrap_or(false)
    })
}

fn tab_dragged(cx: &App) -> bool {
    cx.active_drag_value::<crate::window::chrome::TabDrag>()
        .is_some()
}

impl BrowserWindowView {
    pub(super) fn on_compact_address(
        &mut self,
        msg: CompactAddressMsg,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match msg {
            CompactAddressMsg::Press(tab) => {
                self.let_go_of_selection();
                self.press_address(tab, window, cx);
            }
            CompactAddressMsg::PressTopApp(tab) => {
                self.let_go_of_selection();
                self.press_top_app(tab, window, cx);
            }
            CompactAddressMsg::PressEdited => self.press_in_field(false, window, cx),
            CompactAddressMsg::PressIcon => {
                self.let_go_of_selection();
                self.open_panel(false, None, window, cx);
            }
            CompactAddressMsg::HoverTopApp {
                tab,
                epoch,
                hovered,
            } => self.hover_top_app(tab, epoch, hovered, cx),
        }
    }

    fn let_go_of_selection(&self) {
        let window = self.state.window(self.window_id.as_str());
        if window.is_some_and(|window| !window.chrome.selection.is_empty()) {
            self.host.dispatch(Action::SelectTabs {
                window: self.window_id.clone(),
                tabs: Vec::new(),
            });
        }
    }

    pub(super) fn hides_sidebar_field(&self) -> bool {
        self.state.compact_address_in(self.window_id.as_str())
            || theme::theme_look::hides("addressField")
            || theme::theme_look::address_field_bottom()
    }

    pub(super) fn shows_toolbar_field(&self, layout: &ChromeLayout) -> bool {
        !layout.sidebar_shows_address()
            && layout.toolbar > 0.0
            && !self.state.compact_address_in(self.window_id.as_str())
    }

    fn address_phase(&self) -> Option<Phase> {
        self.ui
            .compact_address
            .as_ref()
            .map(|address| address.phase)
    }

    pub(crate) fn editing_in_tab(&self) -> bool {
        self.address_phase() == Some(Phase::InlineEdit)
    }

    pub(crate) fn address_in_tab(&self) -> bool {
        matches!(self.address_phase(), Some(Phase::Full | Phase::InlineEdit))
    }

    pub(super) fn panel_input_shown(&self) -> bool {
        self.panel.is_open() || self.editing_in_tab()
    }

    pub(super) fn panel_style(&self, variant: Variant) -> InputStyle {
        let beside_row = self.address_phase() == Some(Phase::Edit) && self.sidebar_holds_address();
        InputStyle {
            selection_reach: if beside_row { SELECTION_REACH } else { 0.0 },
            ..field_style(&self.look, variant)
        }
    }

    fn inline_style(&self) -> InputStyle {
        let look = if self.sidebar_holds_address() {
            self.look.ink()
        } else {
            &self.look
        };
        InputStyle {
            font_size: look.points(INLINE_FONT),
            ..field_style(look, Variant::Dropdown)
        }
    }

    pub(super) fn shown_panel_style(&self) -> Option<InputStyle> {
        if self.panel.is_open() {
            Some(self.panel_style(self.panel.variant))
        } else {
            self.editing_in_tab().then(|| self.inline_style())
        }
    }

    pub(crate) fn edited_tab(&self) -> Option<TabId> {
        let address = self.ui.compact_address.as_ref()?;
        (address.phase != Phase::Full).then(|| address.tab.clone())
    }

    fn sidebar_holds_address(&self) -> bool {
        compact_address::sidebar_holds_address(&self.state, self.window_id.as_str())
    }

    pub(super) fn address_draft(&self, new_tab: bool, cx: &App) -> Option<String> {
        (!new_tab && self.editing_in_tab())
            .then(|| self.panel.draft_in_tab(cx))
            .flatten()
    }

    pub(super) fn list_for_draft(&mut self, cx: &mut Context<Self>) {
        let state = Arc::clone(&self.state);
        self.panel.resume_draft(&state, &self.window_id, cx);
    }

    pub(super) fn take_panel_input(
        &mut self,
        event: &InputEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !self.editing_in_tab() {
            self.panel_input(event, window, cx);
            return;
        }
        match event {
            InputEvent::Changed { .. } => {
                self.note_chrome_edit_for_popup();
                self.panel.typed_in_tab(cx);
            }
            InputEvent::Submit(_) | InputEvent::Cancel => self.panel_input(event, window, cx),
            InputEvent::MouseDown { shift } => self.press_in_field(*shift, window, cx),
            InputEvent::Up | InputEvent::Down | InputEvent::Tab => {}
        }
    }

    pub(super) fn edit_beside_row(
        &mut self,
        new_tab: bool,
        active: Option<&Tab>,
        cx: &mut Context<Self>,
    ) -> bool {
        self.end_address(cx);
        if new_tab || active.is_some_and(|tab| tab.live.peek) {
            return false;
        }
        let row = compact_address::row_tab(&self.state, self.window_id.as_str());
        self.ui.compact_address = row.map(|tab| CompactAddress {
            tab,
            phase: Phase::Edit,
        });
        self.ui.compact_address.is_some() && self.sidebar_holds_address()
    }

    fn press_address(&mut self, tab: TabId, window: &mut Window, cx: &mut Context<Self>) {
        if self.panel.is_open() && !self.panel.is_hero() {
            self.close_panel(window, cx);
        }
        if !self.shows_address_of(&tab) {
            self.open_panel(false, None, window, cx);
            return;
        }
        self.ui.compact_address =
            compact_address::after_press(self.ui.compact_address.as_ref(), &tab);
        self.report_field_presses(cx);
        if self.editing_in_tab() {
            let style = self.inline_style();
            let state = Arc::clone(&self.state);
            let url = state
                .tab(tab.as_str())
                .map(|tab| tab.url.clone())
                .unwrap_or_default();
            self.panel.edit_in_tab(&state, &url, style, window, cx);
        }
        cx.notify();
    }

    fn shows_address_of(&self, tab: &TabId) -> bool {
        let home = self.host.extension_new_tab_page(&self.window_id, tab);
        self.state
            .active_tab(self.window_id.as_str())
            .is_some_and(|active| {
                active.id == *tab && compact_address::has_address(active, home.as_deref())
            })
    }

    fn press_top_app(&mut self, tab: TabId, window: &mut Window, cx: &mut Context<Self>) {
        if self.editing_in_tab() {
            return;
        }
        let expands = self.address_phase() != Some(Phase::Full);
        self.press_address(tab.clone(), window, cx);
        if expands && self.address_phase() == Some(Phase::Full) {
            self.expand_top_app(tab, true, cx);
        }
    }

    fn report_field_presses(&mut self, cx: &mut Context<Self>) {
        let editing = self.editing_in_tab();
        self.panel
            .input
            .update(cx, |input, cx| input.set_report_mouse_down(editing, cx));
    }

    fn end_address(&mut self, cx: &mut Context<Self>) -> Option<Phase> {
        let ended = self.ui.compact_address.take()?;
        let view = cx.entity().downgrade();
        cx.defer(move |cx| {
            let _ = view.update(cx, |view, cx| view.report_field_presses(cx));
        });
        if self.top_app_expansion_is(&ended.tab, true, None) {
            self.expand_top_app(ended.tab, false, cx);
        }
        cx.notify();
        Some(ended.phase)
    }

    pub(super) fn leave_address(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.end_address(cx) == Some(Phase::InlineEdit) {
            self.refocus_page(window, cx);
        }
    }

    pub(super) fn end_address_editing(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.ui.compact_address.is_none() {
            return;
        }
        if self.panel.is_open() && !self.panel.is_hero() {
            self.close_panel(window, cx);
        }
        self.end_address(cx);
    }

    fn top_app_expansion_is(&self, tab: &TabId, open: bool, epoch: Option<u64>) -> bool {
        self.ui
            .top_app_expansion
            .as_ref()
            .is_some_and(|(shown, shown_open, shown_epoch)| {
                shown == tab && *shown_open == open && epoch.is_none_or(|it| it == *shown_epoch)
            })
    }

    fn set_top_app_expansion(&mut self, tab: TabId, open: bool, cx: &mut Context<Self>) -> u64 {
        let epoch = self.ui.top_app_expansion_epoch.wrapping_add(1);
        self.ui.top_app_expansion_epoch = epoch;
        self.ui.top_app_expansion = Some((tab, open, epoch));
        cx.notify();
        epoch
    }

    fn expand_top_app(&mut self, tab: TabId, open: bool, cx: &mut Context<Self>) {
        let epoch = self.set_top_app_expansion(tab.clone(), open, cx);
        if open {
            return;
        }
        self.after(GONE_AFTER_CLOSING, cx, move |view, cx| {
            if view.top_app_expansion_is(&tab, false, Some(epoch)) {
                view.ui.top_app_expansion = None;
                cx.notify();
            }
        });
    }

    fn hover_top_app(&mut self, tab: TabId, epoch: u64, hovered: bool, cx: &mut Context<Self>) {
        if !self.top_app_expansion_is(&tab, true, Some(epoch)) {
            return;
        }
        if hovered {
            self.set_top_app_expansion(tab, true, cx);
            return;
        }
        self.after(CLOSES_AFTER_LEAVING, cx, move |view, cx| {
            if view.top_app_expansion_is(&tab, true, Some(epoch)) && !view.editing_in_tab() {
                view.end_address(cx);
            }
        });
    }

    fn after(
        &self,
        wait: Duration,
        cx: &mut Context<Self>,
        then: impl FnOnce(&mut Self, &mut Context<Self>) + 'static,
    ) {
        cx.spawn(async move |view, cx| {
            cx.background_executor().timer(wait).await;
            let _ = view.update(cx, |view, cx| then(view, cx));
        })
        .detach();
    }

    pub(super) fn on_any_press(
        &mut self,
        event: &MouseDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.pointer_exited = false;
        if self.address_in_tab() && !self.on_address_row(event.position) {
            self.leave_address(window, cx);
        }
    }

    pub(super) fn on_any_release(
        &mut self,
        _: &MouseUpEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.address_in_tab() && tab_dragged(cx) {
            self.leave_address(window, cx);
        }
    }

    pub(super) fn follow_address_row(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.ui.live_feed = crate::live::feed::for_host(self.host.as_ref(), cx);
        let id = self.window_id.as_str();
        let listed = self
            .state
            .active_tab(id)
            .zip(self.ui.live_feed.as_ref())
            .filter(|(tab, feed)| self.sidebar_holds_address() && feed.lists(tab));
        if let Some((tab, _)) = listed {
            compact_address::forget_row(id, &tab.id);
        }
        if self.address_in_tab() && (listed.is_some() || tab_dragged(cx)) {
            cx.defer_in(window, Self::leave_address);
        }
    }

    fn on_address_row(&self, position: Point<Pixels>) -> bool {
        let sides = if self.sidebar_holds_address() {
            row_reach()
        } else {
            Edges {
                left: px(GAP / 2.0),
                right: px(GAP / 2.0),
                ..Edges::default()
            }
        };
        self.ui.compact_address.as_ref().is_some_and(|address| {
            compact_address::row_bounds(self.window_id.as_str(), &address.tab)
                .is_some_and(|row| row.extend(sides).contains(&position))
        })
    }

    pub(super) fn copy_shown_address(
        &mut self,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.copies_shown_address(&event.keystroke, window, cx) {
            cx.stop_propagation();
        }
    }

    fn escapes_shown_address(
        &mut self,
        keystroke: &Keystroke,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let escapes = keystroke.key == "escape"
            && !keystroke.modifiers.modified()
            && self.address_phase() == Some(Phase::Full)
            && self.address_on_screen();
        if escapes {
            self.on_dismiss(&Dismiss, window, cx);
        }
        escapes
    }

    fn gives_page_the_keys(
        &mut self,
        keystroke: &Keystroke,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let copies = keystroke.key == "c" && crate::keybindings::primary_held(&keystroke.modifiers);
        if !copies && self.address_phase() == Some(Phase::Full) {
            self.leave_address(window, cx);
        }
        false
    }

    fn address_on_screen(&self) -> bool {
        self.layout
            .as_ref()
            .zip(self.ui.compact_address.as_ref())
            .is_some_and(|(layout, address)| {
                let window = self.window_id.as_str();
                let strip_out = layout.shows_strip_peek(false)
                    && crate::sidebar::tab_strip::with_peek(&self.window_id, |peek| peek.out);
                strip_out && compact_address::row_bounds(window, &address.tab).is_some()
                    || compact_address::shown_row(layout, window, &address.tab).is_some()
            })
    }

    fn copies_shown_address(
        &self,
        keystroke: &Keystroke,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> bool {
        if keystroke.key != "c"
            || keystroke.modifiers != crate::keybindings::primary_modifiers()
            || self.rename_input.focus_handle(cx).is_focused(window)
            || !self.address_on_screen()
        {
            return false;
        }
        let shown = self
            .ui
            .compact_address
            .as_ref()
            .filter(|address| address.phase == Phase::Full)
            .and_then(|address| self.state.tab(address.tab.as_str()));
        if let Some(tab) = shown {
            cx.write_to_clipboard(ClipboardItem::new_string(tab.url.clone()));
        }
        shown.is_some()
    }

    pub(super) fn reconcile_address(&mut self, cx: &mut Context<Self>) {
        let window = self.window_id.as_str();
        let compact = self.state.compact_address_in(window);
        let active = self.state.active_tab(window).map(|tab| tab.id.clone());
        let expansion = self.ui.top_app_expansion.as_ref();
        if expansion.is_some_and(|(tab, _, _)| !compact || active.as_ref() != Some(tab)) {
            self.ui.top_app_expansion = None;
        }
        let current = self.ui.compact_address.clone();
        if compact_address::reconcile(current, active.as_ref(), compact).is_none()
            || self.address_lost_its_place()
        {
            self.end_address(cx);
        }
    }

    fn address_lost_its_place(&self) -> bool {
        let window = self.window_id.as_str();
        let on_top = self.state.effective_layout(window) == EffectiveLayout::TopStrip;
        let shown = self
            .ui
            .compact_address
            .as_ref()
            .filter(|address| address.phase != Phase::Edit)
            .and_then(|address| self.state.tab(address.tab.as_str()));
        shown.is_some_and(|tab| {
            let top_app = state::pin_share::is_top_app(tab);
            (on_top && tab.pin.is_some())
                || (top_app && !self.top_app_expansion_is(&tab.id, true, None))
        })
    }

    fn press_in_field(&mut self, shift: bool, window: &mut Window, cx: &mut Context<Self>) {
        let Some(address) = &self.ui.compact_address else {
            return;
        };
        let tab = address.tab.clone();
        let edited = self.state.tab(tab.as_str());
        let top_app = edited.is_some_and(|tab| state::pin_share::is_top_app(tab));
        if !shift && (top_app || self.panel.draft_in_tab(cx).is_some()) {
            return;
        }
        let msg = if shift {
            Msg::OpenCommandPanel {
                new_tab: false,
                text: None,
            }
        } else {
            Msg::Rename(Some(RenameTarget::Tab(tab)))
        };
        cx.defer_in(window, move |view, window, cx| {
            view.handle(msg, window, cx);
        });
    }
}
