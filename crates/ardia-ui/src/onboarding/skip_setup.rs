use ardia_theme::tokens::space;
use gpui::{AnyElement, Context, MouseButton, ParentElement, Styled, Window, div, prelude::*};

use super::flow::{Flow, QuestionId, Step};
use super::parts::{COLUMN_PAD, TITLE_BAR};
use super::{OnboardingWindowView, parts};
use crate::host::{OnboardingRecord, OnboardingSystemChoice, UtilityWindowKind};
use crate::scale::px;

#[derive(Clone, Copy)]
pub(super) enum LeaveReason {
    Finish,
    Skip,
    Tour,
}

pub(super) fn record(flow: &Flow) -> OnboardingRecord {
    OnboardingRecord {
        completed: true,
        step: Some(flow.step.key().to_owned()),
        source: flow.source.map(|source| source.key().to_owned()),
        preset: Some(flow.preset.key().to_owned()),
    }
}

impl OnboardingWindowView {
    pub(super) fn footer_exit_actions(
        &mut self,
        id: QuestionId,
        cx: &mut Context<Self>,
    ) -> Vec<AnyElement> {
        let mut actions = Vec::new();
        if id == QuestionId::Source && !self.skip_setup_hovered.get() {
            actions.push(self.setup_code_link(cx));
        }
        actions
    }

    pub(super) fn grouped_skip_actions(
        &mut self,
        id: QuestionId,
        skip: AnyElement,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let show_skip_setup = !self.flow.redo && id != QuestionId::Outro;
        let skip_setup = show_skip_setup.then(|| {
            let click = self.listen(cx, |this, _, cx| this.skip_setup(cx));
            parts::secondary_button(
                "onboarding-skip-setup",
                "Skip setup",
                false,
                &self.ink(),
                click,
            )
        });
        let show_skip_setup = self.skip_setup_hovered.get() && show_skip_setup;
        let hover = cx.listener(|this, hovered: &bool, _, cx| {
            if this.skip_setup_hovered.get() != *hovered {
                this.skip_setup_hovered.set(*hovered);
                cx.notify();
            }
        });
        div()
            .id("onboarding-skip-actions")
            .flex()
            .flex_row()
            .items_center()
            .gap(px(space::ML))
            .child(skip)
            .when_some(skip_setup.filter(|_| show_skip_setup), |this, button| {
                this.child(button)
            })
            .on_hover(hover)
            .into_any_element()
    }

    pub(super) fn skip_setup(&mut self, cx: &mut Context<Self>) {
        if self.flow.redo || self.leaving.is_some() {
            return;
        }
        if self.flow.step == Step::Source && self.flow.source.is_some() {
            let effects = self.flow.source_patch(&self.context());
            self.apply(super::flow::split_layout(effects, false));
        }
        self.apply(super::flow::split_layout(self.flow.draft.clone(), false));
        if let Some(share) = self.flow.extras.share {
            self.host
                .set_sharing(share, ardia_telemetry::SharingSource::Onboarding, None);
        }
        if let Some(pins) = self.flow.extras.pins.clone() {
            self.pin_sites(&pins);
        }
        let extras = &self.flow.extras;
        if extras.set_default.is_some()
            || extras.trial.is_some()
            || extras.dock.is_some()
            || extras.login.is_some()
        {
            let set_default = extras.set_default.unwrap_or(false);
            let trial = extras.trial.unwrap_or(false);
            let wants_default = !self.system.is_default && (set_default || trial);
            self.host.apply_onboarding_system(OnboardingSystemChoice {
                set_default: wants_default && set_default,
                trial: wants_default && trial,
                login: extras.login.unwrap_or(self.system.login_enabled),
                dock: extras.dock.unwrap_or(false)
                    && self.system.dock_available
                    && !self.system.in_dock,
            });
        }
        if let Some(icon) = self.flow.extras.app_icon.clone() {
            self.host.set_app_icon(icon);
        }
        let now = crate::sidebar::motion_clock::now();
        self.host
            .intro_music(crate::host::IntroMusicCommand::Stop { fade: 0.35 });
        self.host.save_onboarding(record(&self.flow));
        self.leaving = Some((now, LeaveReason::Skip));
        self.overlay.leave(now);
        cx.notify();
    }

    pub(super) fn dismiss(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        match self.leaving.map(|(_, reason)| reason) {
            Some(LeaveReason::Tour) => {
                if let Some(target) = self.target.clone() {
                    let keys = crate::keybindings::hint(&self.state, "toggleSidebar");
                    super::tour::start(target, keys, cx);
                }
            }
            Some(LeaveReason::Skip) => {
                if let Some(target) = self.target.clone() {
                    self.host.raise_window(target);
                }
            }
            _ if self.flow.redo => {
                crate::settings::request_pane(crate::settings::rows::Pane::General, cx);
                self.host.open_utility_window(UtilityWindowKind::Settings);
            }
            _ => {}
        }
        window.remove_window();
    }

    pub(super) fn header(&self, cx: &mut Context<Self>) -> AnyElement {
        let ink = self.ink();
        let cancel = self.listen(cx, |this, window, cx| this.cancel(window, cx));
        div()
            .h(px(TITLE_BAR))
            .flex_none()
            .px(px(COLUMN_PAD))
            .flex()
            .flex_row()
            .items_center()
            .justify_end()
            .on_mouse_down(MouseButton::Left, |_, window, _| {
                crate::sidebar::header::move_window_natively(window)
            })
            .when(self.flow.redo, |this| {
                this.child(
                    div()
                        .id("onboarding-cancel")
                        .cursor_pointer()
                        .text_size(px(crate::primitives::tokens::type_size::body()))
                        .text_color(ink.subtitle)
                        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                        .on_click(cancel)
                        .child(crate::i18n::t("Cancel")),
                )
            })
            .into_any_element()
    }
}
