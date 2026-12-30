use gpui::{App, Window};
use state::omnibox::readable::readable_url;
use state::windows::CommandBarPlacementState;
use state::{BrowserState, WindowId};

use super::CommandPanel;
use super::frame::Variant;
use crate::primitives::text_input::{Edit, InputStyle};

impl CommandPanel {
    pub fn edit_in_tab(
        &mut self,
        state: &BrowserState,
        url: &str,
        style: InputStyle,
        window: &mut Window,
        cx: &mut App,
    ) {
        let field = CommandBarPlacementState::Field;
        self.start(
            state,
            Variant::Dropdown,
            url,
            None,
            field,
            style,
            true,
            window,
            cx,
        );
        self.open = false;
    }

    pub fn typed_in_tab(&mut self, cx: &App) {
        self.typed = self.input.read(cx).typed().to_owned();
        self.edited = true;
    }

    pub fn draft_in_tab(&self, cx: &App) -> Option<String> {
        self.edited.then(|| self.input.read(cx).text().to_owned())
    }

    pub fn resume_draft(&mut self, state: &BrowserState, window: &WindowId, cx: &mut App) {
        self.edited = true;
        let kept = Edit {
            deleting: true,
            ..Edit::default()
        };
        self.refresh(state, window, kept, state::store::now_ms(), cx);
    }

    pub(super) fn asked_text(&self) -> &str {
        let untouched = !self.edited && self.scope.is_none() && !self.initial_text.is_empty();
        if untouched && self.typed == readable_url(&self.initial_text) {
            &self.initial_text
        } else {
            &self.typed
        }
    }

    pub fn copies_page_url(&self, page_url: Option<&str>, cx: &App) -> bool {
        let input = self.input.read(cx);
        self.open
            && !self.variant.hero()
            && self.new_tab.is_none()
            && !self.initial_text.is_empty()
            && page_url == Some(self.initial_text.as_str())
            && input.text() == readable_url(&self.initial_text)
            && input.selection() == (0..input.text().len())
    }
}
