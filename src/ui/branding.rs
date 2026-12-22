//! What the free license leaves out, and the Pro license unlocks.
//!
//! The escribo watermark: free copies always show it, in the preview and in
//! every export, whatever the Watermark switch, presets or custom watermark
//! text say.
//!
//! The Pro features: presets, the profile's own colours and fills (gradients
//! included), advanced styling, profiles and their import and export. These
//! lock only once Pro licenses are on sale (`PRO_LOCK`), so no release takes
//! a feature away that nobody can buy back.
//!
//! A commercial trial or license lifts both. Settings are never changed by
//! the lock: what is drawn and exported goes through `effective_settings`,
//! so buying a license brings back everything as it was.

use super::Editor;
use crate::license::Status;
use crate::settings::{Kit, Settings};
use crate::theme::Theme;
use gpui::{
    App, Context, ParentElement, PromptLevel, StatefulInteractiveElement, Styled, Window, div,
    prelude::FluentBuilder as _, px,
};

/// Whether the Pro features are locked for copies without Pro.
pub(crate) const PRO_LOCK: bool = crate::license::ON_SALE;

/// What a personal user is told when they try to remove the watermark.
const MESSAGE: &str = "Removing the escribo watermark needs a commercial license";
const DETAIL: &str = "The free personal license always shows the escribo watermark. A commercial license \
                      lets you turn it off or replace it with your own text.";

/// What the Pro features are, for the dialogs that explain the lock.
const PRO_DETAIL: &str = "escribo is free for personal use, with the full annotation toolkit, redact and crop, and \
                          solid fills. escribo Pro adds presets, your own brand colours, gradient fills, advanced \
                          styling and brand profiles, for $49 once.";

/// Whether a copy with this license gets the Pro features. Tests for the
/// states that unlock them, so any new locked state stays locked.
pub fn pro_allowed(status: Status, lock: bool) -> bool {
    !lock || matches!(status, Status::Trial { .. } | Status::Licensed)
}

impl Editor {
    /// Whether this copy must show the escribo watermark.
    pub(crate) fn branding_required(&self, cx: &App) -> bool {
        !matches!(self.license.read(cx).status(), Status::Trial { .. } | Status::Licensed)
    }

    /// Whether this copy has the Pro features.
    pub(crate) fn pro_unlocked(&self, cx: &App) -> bool {
        pro_allowed(self.license.read(cx).status(), PRO_LOCK)
    }

    /// The settings as they apply to what is drawn and exported: the user's
    /// own, with the escribo watermark forced on for personal copies and the
    /// Pro features taken out without Pro. The saved settings are left alone,
    /// so a later license restores them.
    pub(crate) fn effective_settings(&self, cx: &App) -> Settings {
        let mut s = self.s(cx).clone();
        if !self.pro_unlocked(cx) {
            crate::render::strip_pro(&mut s);
        }
        if self.branding_required(cx) {
            crate::render::force_branding(&mut s);
        }
        s
    }

    /// The active profile's kit as it applies here (see `effective_settings`).
    pub(crate) fn kit_in_use(&self, cx: &App) -> Kit {
        if self.pro_unlocked(cx) { self.s(cx).kit().clone() } else { self.effective_settings(cx).kit().clone() }
    }

    /// Says why the watermark stays, and offers to buy a license.
    pub(crate) fn explain_watermark_license(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !crate::license::ON_SALE {
            // Commercial licenses aren't on sale yet: nothing to buy.
            let detail = format!("{DETAIL} Commercial licenses go on sale soon.");
            let _ = window.prompt(PromptLevel::Info, MESSAGE, Some(&detail), &["OK"], cx);
            return;
        }
        self.offer_license(
            "Removing the escribo watermark needs escribo Pro",
            "The free version always shows the escribo watermark. escribo Pro lets you turn it off or replace it \
             with your own text, for $49 once.",
            window,
            cx,
        );
    }

    /// Says that `feature` is part of Pro, and offers to buy it.
    pub(crate) fn explain_pro(&mut self, feature: &str, window: &mut Window, cx: &mut Context<Self>) {
        let message = format!("{feature} {} part of escribo Pro", if feature.ends_with('s') { "are" } else { "is" });
        self.offer_license(&message, PRO_DETAIL, window, cx);
    }

    fn offer_license(&mut self, message: &str, detail: &str, window: &mut Window, cx: &mut Context<Self>) {
        let answer = window.prompt(PromptLevel::Info, message, Some(detail), &["Get escribo Pro", "Not now"], cx);
        cx.spawn(async move |_, cx| {
            if answer.await == Ok(0) {
                cx.update(|cx| cx.open_url(crate::license::PRICING_URL));
            }
        })
        .detach();
    }

    /// The note that stands in for a Pro feature's controls without Pro.
    pub(crate) fn pro_lock_note(
        &self,
        id: &'static str,
        text: &str,
        theme: &Theme,
        cx: &mut Context<Self>,
    ) -> gpui::Div {
        div()
            .mb(px(14.0))
            .p(px(10.0))
            .flex()
            .items_center()
            .gap(px(10.0))
            .border_1()
            .border_color(theme.border)
            .rounded(px(8.0))
            .bg(theme.sunken)
            .child(
                div()
                    .flex_1()
                    .min_w(px(0.0))
                    .text_size(px(11.5))
                    .line_height(px(17.0))
                    .text_color(theme.muted)
                    .child(text.to_string()),
            )
            .when(crate::license::ON_SALE, |el| {
                el.child(
                    super::widgets::button(id, "Get Pro", theme)
                        .on_click(cx.listener(|_, _, _, cx| cx.open_url(crate::license::PRICING_URL))),
                )
            })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_trial_or_a_license_unlocks_pro() {
        let all = [
            Status::Unchosen,
            Status::Personal,
            Status::Trial { days_left: 3 },
            Status::TrialEnded,
            Status::Disabled,
            Status::Licensed,
        ];
        for s in all {
            assert_eq!(pro_allowed(s, true), matches!(s, Status::Trial { .. } | Status::Licensed), "{s:?}");
            // Until Pro is on sale, nobody loses anything.
            assert!(pro_allowed(s, false), "{s:?}");
        }
    }
}
