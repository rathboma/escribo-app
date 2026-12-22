//! The license dialog: on first run it asks whether escribo is for personal
//! or commercial use, and it can be opened again from the title bar's badge.

use super::widgets::{button, icon, mark, primary_button};
use super::{Editor, LicenseView};
use crate::license::{ON_SALE, PRICING_URL, Status, TRIAL_DAYS};
use crate::theme::{self, Theme};
use gpui::{
    AnyElement, Context, FontWeight, InteractiveElement, IntoElement, MouseButton, ParentElement,
    StatefulInteractiveElement, Styled, Window, div, prelude::FluentBuilder as _, px,
};

fn heading(text: impl Into<String>, theme: &Theme) -> gpui::Div {
    div().text_size(px(16.0)).font_weight(FontWeight(700.0)).text_color(theme.text).child(text.into())
}

fn body(text: impl Into<String>, theme: &Theme) -> gpui::Div {
    div().text_size(px(12.5)).line_height(px(19.0)).text_color(theme.muted).child(text.into())
}

/// The window's own title: what the taskbar and window switcher show.
pub(super) fn window_title(status: Status) -> String {
    match status {
        Status::Personal => "escribo — Personal use only".into(),
        _ => "escribo".into(),
    }
}

impl Editor {
    pub(crate) fn license_status(&self, cx: &gpui::App) -> Status {
        self.license.read(cx).status()
    }

    /// The license dialog's page, and whether it must be answered before
    /// escribo can be used. None when it is closed.
    pub(crate) fn license_overlay(&self, cx: &gpui::App) -> Option<(LicenseView, bool)> {
        match self.license_status(cx) {
            Status::Unchosen => Some((self.license_view.unwrap_or(LicenseView::Choose), true)),
            // The trial is over, or the license was disabled: escribo is locked until a license is bought
            // or the free personal license is chosen.
            Status::TrialEnded | Status::Disabled => Some((self.license_view.unwrap_or(LicenseView::Commercial), true)),
            _ => self.license_view.map(|v| (v, false)),
        }
    }

    fn locked(&self, cx: &gpui::App) -> bool {
        matches!(self.license_status(cx), Status::Unchosen | Status::TrialEnded | Status::Disabled)
    }

    /// A new window takes its title from the license.
    pub(super) fn license_opened(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        window.set_window_title(&window_title(self.license_status(cx)));
    }

    /// The choice changed, maybe in another window: every window closes its
    /// dialog and retitles itself.
    pub(super) fn license_changed(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        window.set_window_title(&window_title(self.license_status(cx)));
        self.license_view = None;
        self.personal_ticked = false;
        self.license_key_error = None;
        cx.notify();
    }

    /// Opens the dialog from the title bar's badge, on the page that fits.
    pub(crate) fn open_license(&mut self, cx: &mut Context<Self>) {
        let status = self.license_status(cx);
        self.popover = None;
        self.prefs = None;
        self.color_picker = None;
        self.personal_ticked = status == Status::Personal;
        self.license_key_error = None;
        self.license_view = Some(match status {
            Status::Trial { .. } | Status::TrialEnded | Status::Disabled | Status::Licensed => LicenseView::Commercial,
            _ => LicenseView::Choose,
        });
        cx.notify();
    }

    /// Closes the dialog, unless a choice still has to be made.
    pub(crate) fn close_license(&mut self, cx: &mut Context<Self>) {
        if !self.locked(cx) {
            self.license_view = None;
            cx.notify();
        }
    }

    fn show_license_page(&mut self, view: LicenseView, cx: &mut Context<Self>) {
        if view == LicenseView::Personal {
            self.personal_ticked = self.license_status(cx) == Status::Personal;
        }
        self.license_key_error = None;
        self.license_view = Some(view);
        cx.notify();
    }

    /// "Paste license key": reads a key from the clipboard. A genuine one is
    /// checked with escriboapp.com, then licenses every window at once;
    /// anything else explains itself. Without an answer (offline, say) a
    /// genuine key is taken as it is, and the hourly check follows up.
    fn paste_license_key(&mut self, cx: &mut Context<Self>) {
        use crate::license_check::{Answer, ask};
        let pasted = cx.read_from_clipboard().and_then(|c| c.text()).unwrap_or_default();
        let found = crate::license_key::find_in(&pasted);
        let Some(info) = found.as_deref().and_then(crate::license_key::verify) else {
            self.license_key_error = Some(if found.is_some() {
                "That license key isn't valid. Make sure you copied all of it, then try again."
            } else {
                "Copy your license key first (from your purchase page or escriboapp.com/account), then \
                 click Paste license key."
            });
            cx.notify();
            return;
        };
        let id = info.license_id_hex();
        self.license_key_error = None;
        self.license_checking = Some(cx.spawn(async move |this, cx| {
            let answer = cx.background_executor().spawn(async move { ask(&id) }).await;
            this.update(cx, |this, cx| {
                this.license_checking = None;
                if answer == Answer::Invalid {
                    this.license_key_error = Some(
                        "That license key has been disabled. Ask whoever bought it for a new one, or make one at \
                         escriboapp.com/account.",
                    );
                } else {
                    this.license.update(cx, |m, cx| {
                        m.update(cx, |l| {
                            l.enter_key(&pasted);
                        })
                    });
                }
                cx.notify();
            })
            .ok();
        }));
        cx.notify();
    }

    pub(super) fn render_license(
        &mut self,
        view: LicenseView,
        forced: bool,
        theme: &Theme,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let status = self.license_status(cx);
        let content = match view {
            LicenseView::Choose => self.license_choose(status, forced, theme, cx),
            LicenseView::Personal => self.license_personal(theme, cx),
            LicenseView::Commercial => self.license_commercial(status, theme, cx),
        };
        let footer = self.license_footer(view, status, forced, theme, cx);
        super::chrome::Frame::new(window.window_decorations())
            .round(div().id("license"))
            .absolute()
            .inset_0()
            .flex()
            .items_center()
            .justify_center()
            .p(px(20.0))
            .bg(theme.scrim)
            .occlude()
            .on_mouse_down(MouseButton::Left, cx.listener(|this, _, _, cx| this.close_license(cx)))
            .child(
                div()
                    .id("license-panel")
                    .w(px(520.0))
                    .max_w_full()
                    .max_h_full()
                    .overflow_y_scroll()
                    .flex()
                    .flex_col()
                    .gap(px(18.0))
                    .p(px(24.0))
                    .bg(theme.bg)
                    .border_1()
                    .border_color(theme.border)
                    .rounded(px(12.0))
                    .shadow(vec![gpui::BoxShadow::new(px(0.0), px(30.0), gpui::rgba(0x0000008c)).blur_radius(px(70.0))])
                    .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                    .child(content)
                    .children(footer),
            )
            .into_any_element()
    }

    fn license_choose(&mut self, status: Status, forced: bool, theme: &Theme, cx: &mut Context<Self>) -> AnyElement {
        let card = |id: &'static str, title: &str, price: &str, text: &str, current: bool, view: LicenseView| {
            let hover = theme.hover;
            div()
                .id(id)
                .flex_1()
                .min_w(px(0.0))
                .p(px(14.0))
                .flex()
                .flex_col()
                .gap(px(6.0))
                .rounded(px(10.0))
                .border_1()
                .border_color(if current { theme.accent } else { theme.border })
                .bg(theme.sunken)
                .cursor_pointer()
                .hover(move |s| s.bg(hover))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .child(
                            div()
                                .text_size(px(14.0))
                                .font_weight(FontWeight(700.0))
                                .text_color(theme.text)
                                .child(title.to_string()),
                        )
                        .when(current, |d| {
                            d.child(
                                div()
                                    .text_size(px(10.5))
                                    .font_weight(FontWeight(650.0))
                                    .text_color(theme.accent)
                                    .child("Current"),
                            )
                        }),
                )
                .child(
                    div()
                        .text_size(px(12.5))
                        .font_weight(FontWeight(650.0))
                        .text_color(theme.accent)
                        .child(price.to_string()),
                )
                .child(div().text_size(px(12.0)).line_height(px(18.0)).text_color(theme.muted).child(text.to_string()))
                .on_click(cx.listener(move |this, _, _, cx| this.show_license_page(view, cx)))
        };
        let commercial_current = !matches!(status, Status::Unchosen | Status::Personal);
        div()
            .flex()
            .flex_col()
            .gap(px(16.0))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(12.0))
                    .child(mark(34.0))
                    .child(heading(if forced { "Welcome to escribo" } else { "Your license" }, theme)),
            )
            .child(body(
                "How will you use escribo? There's no account or sign-up either way. You can change \
                 this later from the title bar.",
                theme,
            ))
            .child(
                div()
                    .flex()
                    .gap(px(12.0))
                    .child(card(
                        "license-personal",
                        "Personal",
                        "Free",
                        if crate::ui::branding::PRO_LOCK {
                            "Personal projects, students and academics, sole proprietors, and businesses of up to \
                             2 people. No presets or brand styling, and exports show the escribo watermark."
                        } else {
                            "Personal projects, students and academics, sole proprietors, and businesses of up to \
                             2 people. Exports show the escribo watermark."
                        },
                        status == Status::Personal,
                        LicenseView::Personal,
                    ))
                    .child(card(
                        "license-commercial",
                        "Commercial",
                        if ON_SALE { "$49 once, per person" } else { "$49 per person · coming soon" },
                        if crate::ui::branding::PRO_LOCK {
                            "escribo Pro: for work at larger businesses, presets, brand colours, gradients and \
                             no watermark. Try it free for 30 days, no email needed. Nonprofits get 50% off."
                        } else {
                            "For work at larger businesses, and to remove the watermark. Try it free for 30 days, \
                             no email needed. Nonprofits get 50% off."
                        },
                        commercial_current,
                        LicenseView::Commercial,
                    )),
            )
            .into_any_element()
    }

    fn license_personal(&mut self, theme: &Theme, cx: &mut Context<Self>) -> AnyElement {
        let ticked = self.personal_ticked;
        let check_box = div()
            .size(px(18.0))
            .flex_none()
            .flex()
            .items_center()
            .justify_center()
            .rounded(px(5.0))
            .border_1()
            .border_color(if ticked { theme.accent } else { theme.muted })
            .when(ticked, |d| d.bg(theme.accent).child(icon("check", 13.0, theme::WHITE)));
        div()
            .flex()
            .flex_col()
            .gap(px(14.0))
            .child(heading("Personal use", theme))
            .child(body(
                if crate::ui::branding::PRO_LOCK {
                    "escribo is free for personal use. The free license also covers students, \
                     academics, sole proprietors, and businesses of up to 2 people. It has the full annotation \
                     toolkit, redact and crop, and solid fills, and exports always show the escribo watermark. \
                     Presets, brand colours, gradient fills, advanced styling and brand profiles need escribo Pro."
                } else {
                    "escribo is free for personal use. The free license also covers students, \
                     academics, sole proprietors, and businesses of up to 2 people. Exports always show the \
                     escribo watermark: removing it needs a commercial license."
                },
                theme,
            ))
            .child(
                div()
                    .id("license-confirm")
                    .flex()
                    .items_start()
                    .gap(px(10.0))
                    .p(px(12.0))
                    .rounded(px(8.0))
                    .border_1()
                    .border_color(theme.border)
                    .bg(theme.sunken)
                    .cursor_pointer()
                    .child(check_box)
                    .child(
                        div()
                            .flex_1()
                            .min_w(px(0.0))
                            .text_size(px(12.5))
                            .line_height(px(18.0))
                            .text_color(theme.text)
                            .child(
                                "I confirm I'll only use escribo as the free license allows: for personal \
                                 use, as a student or academic, or as a sole proprietor or business of up to 2 \
                                 people.",
                            ),
                    )
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.personal_ticked = !this.personal_ticked;
                        cx.notify();
                    })),
            )
            .child(body("Personal copies show \u{201c}Personal use only\u{201d} in the title bar.", theme))
            .into_any_element()
    }

    fn license_commercial(&mut self, status: Status, theme: &Theme, cx: &mut Context<Self>) -> AnyElement {
        if status == Status::Licensed {
            let id = self.license.read(cx).license.key_info().map(|k| k.license_id_hex()).unwrap_or_default();
            return div()
                .flex()
                .flex_col()
                .gap(px(14.0))
                .child(heading("Commercial license", theme))
                .child(body(
                    "This copy of escribo is licensed for commercial use. Thank you for \
                     supporting escribo.",
                    theme,
                ))
                .child(body(format!("License ID: {id}"), theme))
                .into_any_element();
        }
        let (title, text) = match status {
            Status::Disabled => (
                "This license has been disabled".to_string(),
                format!(
                    "Whoever bought this license turned it off, usually to give it to someone else (license ID {}). \
                     To keep using escribo for work, ask them for a new key. If your use is covered by the free \
                     personal license, switch to it instead.",
                    self.license.read(cx).license.license_id().unwrap_or_default()
                ),
            ),
            Status::TrialEnded if !ON_SALE => (
                "Your free trial has ended".to_string(),
                "Commercial licenses ($49 once, per person) go on sale soon. If your use is covered by the \
                 free personal license (personal projects, students and academics, sole proprietors, \
                 businesses of up to 2 people), switch to it."
                    .to_string(),
            ),
            Status::Trial { days_left } if !ON_SALE => (
                format!("Commercial trial: {days_left} day{} left", crate::settings::plural(days_left as usize)),
                "Commercial licenses go on sale soon: $49 once, per person, with no subscription. \
                 Nonprofits and charities will get 50% off."
                    .to_string(),
            ),
            _ if !ON_SALE => (
                "Commercial use".to_string(),
                format!(
                    "Commercial licenses go on sale soon: $49 once, per person, with no subscription. \
                     Until then, try every feature free for {TRIAL_DAYS} days. No email address needed."
                ),
            ),
            Status::TrialEnded => (
                "Your free trial has ended".to_string(),
                "To keep using escribo for work, buy a license: $49 once, per person, with no subscription. \
                 Nonprofits and charities get 50% off. If your use is covered by the free personal license \
                 (personal projects, students and academics, sole proprietors, businesses of up to 2 people), switch to it \
                 instead."
                    .to_string(),
            ),
            Status::Trial { days_left } => (
                format!("Commercial trial: {days_left} day{} left", crate::settings::plural(days_left as usize)),
                "A commercial license is $49 once, per person, with no subscription. Nonprofits and \
                 charities get 50% off."
                    .to_string(),
            ),
            _ => (
                "Commercial use".to_string(),
                format!(
                    "A commercial license is $49 once, per person, with no subscription. Nonprofits and \
                     charities get 50% off. Not sure yet? Try it free for {TRIAL_DAYS} days first. \
                     No email address needed."
                ),
            ),
        };
        div()
            .flex()
            .flex_col()
            .gap(px(14.0))
            .child(heading(title, theme))
            .child(body(text, theme))
            .when(ON_SALE && status != Status::Disabled, |d| {
                d.child(body("Already bought a license? Copy your key, then click Paste license key.", theme))
            })
            .when_some(self.license_key_error, |d, message| {
                d.child(
                    div()
                        .text_size(px(12.5))
                        .line_height(px(19.0))
                        .font_weight(FontWeight(600.0))
                        .text_color(theme.danger)
                        .child(message),
                )
            })
            .into_any_element()
    }

    fn license_footer(
        &mut self,
        view: LicenseView,
        status: Status,
        forced: bool,
        theme: &Theme,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let buy = |label: &'static str, primary: bool| {
            let el =
                if primary { primary_button("license-buy", label, theme) } else { button("license-buy", label, theme) };
            el.on_click(cx.listener(|_, _, _, cx| cx.open_url(PRICING_URL)))
        };
        let back = button("license-back", "Back", theme)
            .on_click(cx.listener(|this, _, _, cx| this.show_license_page(LicenseView::Choose, cx)));
        let mut start: Vec<AnyElement> = Vec::new();
        let mut end: Vec<AnyElement> = Vec::new();
        match view {
            LicenseView::Choose => {
                if !forced {
                    end.push(
                        button("license-close", "Close", theme)
                            .on_click(cx.listener(|this, _, _, cx| this.close_license(cx)))
                            .into_any_element(),
                    );
                }
            }
            LicenseView::Personal => {
                start.push(back.into_any_element());
                if ON_SALE {
                    end.push(buy("Buy a license", false).into_any_element());
                }
                let ticked = self.personal_ticked;
                end.push(
                    primary_button("license-continue", "Continue", theme)
                        .when(!ticked, |b| b.opacity(0.45).cursor_default())
                        .on_click(cx.listener(|this, _, _, cx| {
                            if this.personal_ticked {
                                let now = crate::license::now();
                                this.license.update(cx, |m, cx| m.update(cx, |l| l.choose_personal(now)));
                            }
                        }))
                        .into_any_element(),
                );
            }
            LicenseView::Commercial => {
                start.push(back.into_any_element());
                if status == Status::Disabled || ON_SALE && status != Status::Licensed {
                    let checking = self.license_checking.is_some();
                    let label = if checking { "Checking…" } else { "Paste license key" };
                    start.push(
                        button("license-paste", label, theme)
                            .when(checking, |b| b.opacity(0.45).cursor_default())
                            .on_click(cx.listener(|this, _, _, cx| {
                                if this.license_checking.is_none() {
                                    this.paste_license_key(cx);
                                }
                            }))
                            .into_any_element(),
                    );
                }
                match status {
                    Status::Licensed => {
                        end.push(
                            primary_button("license-close", "Close", theme)
                                .on_click(cx.listener(|this, _, _, cx| this.close_license(cx)))
                                .into_any_element(),
                        );
                    }
                    Status::TrialEnded | Status::Disabled => {
                        end.push(
                            button("license-personal", "Use the free personal license", theme)
                                .on_click(
                                    cx.listener(|this, _, _, cx| this.show_license_page(LicenseView::Personal, cx)),
                                )
                                .into_any_element(),
                        );
                        if ON_SALE {
                            end.push(buy("Buy license", true).into_any_element());
                        }
                    }
                    Status::Trial { .. } => {
                        if ON_SALE {
                            end.push(buy("Buy license", false).into_any_element());
                        }
                        end.push(
                            primary_button("license-trial", "Continue trial", theme)
                                .on_click(cx.listener(|this, _, _, cx| this.close_license(cx)))
                                .into_any_element(),
                        );
                    }
                    _ => {
                        if ON_SALE {
                            end.push(buy("Buy license", false).into_any_element());
                        }
                        // Coming back from personal use picks the old trial
                        // up where it was rather than starting a new one.
                        let label = if self.license.read(cx).license.trial_used() {
                            "Resume trial"
                        } else {
                            "Start 30-day trial"
                        };
                        end.push(
                            primary_button("license-trial", label, theme)
                                .on_click(cx.listener(|this, _, _, cx| {
                                    let now = crate::license::now();
                                    this.license.update(cx, |m, cx| m.update(cx, |l| l.start_trial(now)));
                                }))
                                .into_any_element(),
                        );
                    }
                }
            }
        }
        if start.is_empty() && end.is_empty() {
            return None;
        }
        Some(
            div()
                .flex()
                .items_center()
                .gap(px(8.0))
                .children(start)
                .child(div().flex_1())
                .children(end)
                .into_any_element(),
        )
    }
}
