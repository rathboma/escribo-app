//! The one thing the free personal license leaves out: removing the escribo
//! watermark. Personal copies always show it, in the preview and in every
//! export, whatever the Watermark switch, presets or custom watermark text
//! say. A commercial trial or license lifts that.

use super::Editor;
use crate::license::Status;
use crate::settings::Settings;
use gpui::{App, Context, PromptLevel, Window};

/// What a personal user is told when they try to remove the watermark.
const MESSAGE: &str = "Removing the escribo watermark needs a commercial license";
const DETAIL: &str = "The free personal license always shows the escribo watermark. A commercial license \
                      lets you turn it off or replace it with your own text.";

impl Editor {
    /// Whether this copy must show the escribo watermark.
    pub(crate) fn branding_required(&self, cx: &App) -> bool {
        !matches!(self.license.read(cx).status(), Status::Trial { .. } | Status::Licensed)
    }

    /// The settings as they apply to what is drawn and exported: the user's
    /// own, with the escribo watermark forced on for personal copies. The
    /// saved settings are left alone, so a later license restores them.
    pub(crate) fn effective_settings(&self, cx: &App) -> Settings {
        let mut s = self.s(cx).clone();
        if self.branding_required(cx) {
            crate::render::force_branding(&mut s);
        }
        s
    }

    /// Says why the watermark stays, and offers to buy a license.
    pub(crate) fn explain_watermark_license(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !crate::license::ON_SALE {
            // Commercial licenses aren't on sale yet: nothing to buy.
            let detail = format!("{DETAIL} Commercial licenses go on sale soon.");
            let _ = window.prompt(PromptLevel::Info, MESSAGE, Some(&detail), &["OK"], cx);
            return;
        }
        let answer = window.prompt(PromptLevel::Info, MESSAGE, Some(DETAIL), &["Buy a license", "OK"], cx);
        cx.spawn(async move |_, cx| {
            if answer.await == Ok(0) {
                cx.update(|cx| cx.open_url(crate::license::PRICING_URL));
            }
        })
        .detach();
    }
}
