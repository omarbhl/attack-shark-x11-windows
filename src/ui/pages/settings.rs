use crate::ui::controls::{heading, icon};
use crate::ui::*;

impl Ui {
    fn update_settings(&self, cx: &Context<Self>, height: Pixels) -> Div {
        let updates = &self.model.updates;
        let busy = updates.busy();
        let last = match updates.last.map(|t| t.elapsed().as_secs() / 60) {
            None => "No successful check this session".to_owned(),
            Some(0) => "Last checked just now".into(),
            Some(n) if n < 60 => format!("Last checked {n} min ago"),
            Some(n) => format!("Last checked {} h ago", n / 60),
        };
        let mut card = panel().p_6().gap_6().child(
            row()
                .child(
                    row().child(icon("refresh", 30.)).child(
                        text("Software updates")
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_size(px(26.)),
                    ),
                )
                .child(
                    Button::new("update-check")
                        .outline()
                        .border_1()
                        .border_color(rgba(BORDER_HIGHLIGHT))
                        .h(px(38.))
                        .px_4()
                        .rounded_full()
                        .label(if updates.checking {
                            "Checking…"
                        } else {
                            "Check for updates"
                        })
                        .disabled(busy)
                        .on_click(cx.listener(|s, _, _, cx| {
                            s.model.updates.check(true);
                            cx.notify()
                        })),
                ),
        );
        if let Some(offer) = &updates.offer {
            card = card
                .min_h((height - px(196.)).min(px(624.)))
                .justify_between();
            let notes = offer.notes();
            let status = if updates.ready() {
                "Waiting for idle".to_string()
            } else if let Some(p) = updates.progress {
                format!("Downloading {p}%")
            } else {
                "Update now".into()
            };
            let detail = div()
                .flex()
                .flex_col()
                .gap_2()
                .flex_1()
                .min_w_0()
                .child(
                    row()
                        .justify_start()
                        .flex_wrap()
                        .child(
                            text("Update available")
                                .text_size(px(23.))
                                .font_weight(FontWeight::SEMIBOLD),
                        )
                        .child(
                            div()
                                .rounded_full()
                                .border_1()
                                .border_color(rgba(0xB9A5F58C))
                                .bg(selected_fill())
                                .px_3()
                                .py_1()
                                .child(
                                    text("Stable")
                                        .text_color(rgb(LAVENDER_HIGHLIGHT))
                                        .text_size(px(11.)),
                                ),
                        ),
                )
                .child(
                    div()
                        .self_start()
                        .rounded(px(9.))
                        .bg(recessed_fill())
                        .border_1()
                        .border_color(rgba(BORDER_HIGHLIGHT))
                        .px_3()
                        .py_2()
                        .child(
                            mono(format!(
                                "v{} → v{}",
                                env!("CARGO_PKG_VERSION"),
                                offer.version
                            ))
                            .text_size(px(19.)),
                        ),
                )
                .child(
                    text(offer.summary.clone())
                        .text_size(px(15.))
                        .text_color(rgb(FROST)),
                )
                .child(
                    Button::new("release-notes")
                        .ghost()
                        .self_start()
                        .px_0()
                        .child(
                            text("View release notes")
                                .text_size(px(15.))
                                .underline()
                                .text_color(rgb(LAVENDER_HIGHLIGHT)),
                        )
                        .child(icon("arrow-up-right", 15.).text_color(rgb(LAVENDER_HIGHLIGHT)))
                        .on_click(move |_, _, cx| cx.open_url(&notes)),
                )
                .child(
                    row()
                        .justify_start()
                        .mt_3()
                        .child(icon("shield-check", 28.).flex_shrink_0())
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .flex_1()
                                .gap_1()
                                .child(
                                    text("Your profiles, macros and settings will be kept.")
                                        .text_size(px(13.)),
                                )
                                .child(
                                    text("The app will restart when your mouse is idle.")
                                        .text_color(rgb(FROST))
                                        .text_size(px(13.)),
                                ),
                        ),
                );
            let actions = div()
                .w(px(205.))
                .flex_shrink_0()
                .flex()
                .flex_col()
                .items_center()
                .gap_2()
                .child(
                    Button::new("update-now")
                        .custom(primary_button(cx))
                        .bg(rgb(LAVENDER))
                        .text_color(rgb(DARK))
                        .w_full()
                        .h(px(46.))
                        .rounded(px(11.))
                        .disabled(busy)
                        .child(
                            text(status)
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(rgb(DARK))
                                .text_size(px(16.)),
                        )
                        .on_click(cx.listener(|s, _, _, cx| {
                            s.model.updates.download();
                            cx.notify()
                        })),
                )
                .children(updates.progress.map(|p| {
                    div().h(px(4.)).w_full().rounded_full().bg(rgb(DARK)).child(
                        div()
                            .h_full()
                            .w(relative(p as f32 / 100.))
                            .rounded_full()
                            .bg(rgb(LAVENDER)),
                    )
                }))
                .child(
                    Button::new("update-skip")
                        .ghost()
                        .disabled(updates.checking)
                        .child(
                            text(if updates.progress.is_some() {
                                "Cancel update"
                            } else {
                                "Skip this version"
                            })
                            .text_color(rgb(FROST))
                            .text_size(px(15.)),
                        )
                        .on_click(cx.listener(|s, _, _, cx| {
                            if s.model.updates.progress.is_some() {
                                s.model.updates.cancel();
                            } else if let Some(v) = s.model.updates.skip() {
                                s.model.store.skipped_version = Some(v);
                                s.model.persist();
                            }
                            cx.notify()
                        })),
                );
            card = card.child(
                row()
                    .bg(elevated_fill())
                    .p_6()
                    .gap_6()
                    .rounded(px(15.))
                    .border_1()
                    .border_color(rgba(BORDER))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_center()
                            .size(px(86.))
                            .mb_10()
                            .rounded_full()
                            .border_1()
                            .border_color(rgb(LAVENDER_HIGHLIGHT))
                            .bg(selected_fill())
                            .child(icon("download", 38.)),
                    )
                    .child(
                        div()
                            .mb_10()
                            .h(px(140.))
                            .w(px(1.))
                            .bg(rgba(BORDER_HIGHLIGHT)),
                    )
                    .child(detail)
                    .child(actions.mb_10()),
            );
        } else if updates.error.is_none() {
            let state = if updates.checking {
                "Checking GitHub Releases…".into()
            } else if let Some(v) = &self.model.store.skipped_version {
                format!("Skipped v{v}. Check manually to review it again.")
            } else if updates.last.is_some() {
                "You’re up to date".into()
            } else {
                "Stable release channel".into()
            };
            card = card.child(
                row()
                    .bg(recessed_fill())
                    .rounded(px(12.))
                    .p_4()
                    .child(row().child(icon("shield-check", 23.)).child(text(state)))
                    .child(mono(format!("v{}", env!("CARGO_PKG_VERSION")))),
            );
        }
        card.children(
            updates
                .error
                .clone()
                .map(|e| text(e).text_color(rgb(CAUTION))),
        )
        .child(
            row()
                .border_t_1()
                .border_color(rgba(BORDER))
                .pt_4()
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap_1()
                        .child(
                            text("Automatically check for updates")
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_size(px(15.)),
                        )
                        .child(text("On startup and once a day").text_color(rgb(MUTED))),
                )
                .child(
                    Switch::new("auto-updates")
                        .checked(self.model.store.check_updates)
                        .accessibility_label("Automatically check for updates")
                        .on_click(cx.listener(|s, enabled, _, cx| {
                            s.model.store.check_updates = *enabled;
                            s.model.persist();
                            cx.notify()
                        })),
                ),
        )
        .child(
            row()
                .justify_start()
                .gap_2()
                .child(icon("clock3", 15.).text_color(rgb(MUTED)))
                .child(text(last).text_color(rgb(MUTED)).text_size(px(12.))),
        )
    }
    fn appearance_settings(&self, cx: &Context<Self>) -> Div {
        let selector = self.dropdown(
            "mouse-image",
            self.model.store.mouse_artwork().0.into(),
            MOUSE_IMAGES
                .iter()
                .map(|(_, label, _)| label.to_string())
                .collect(),
            cx,
            |s, index, _, cx| {
                s.model.store.mouse_image = MOUSE_IMAGES[index].0;
                s.model.persist();
                cx.notify();
            },
        );
        panel()
            .child(heading("mouse", "Mouse appearance", "White or black"))
            .child(
                row()
                    .justify_start()
                    .gap_5()
                    .child(self.mouse_photo())
                    .child(
                        div()
                            .flex_1()
                            .flex()
                            .flex_col()
                            .gap_3()
                            .child(selector)
                            .child(
                                text("Display preference only. Saved automatically on this PC.")
                                    .text_size(px(12.))
                                    .text_color(rgb(MUTED)),
                            ),
                    ),
            )
    }

    fn diagnostic_settings(&self, cx: &Context<Self>) -> Div {
        panel()
            .child(heading("chip", "Diagnostics", "Logs stay on this PC"))
            .child(
                text("A test marker helps identify the moment a problem occurred.")
                    .text_color(rgb(MUTED)),
            )
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .gap_3()
                    .child(
                        Button::new("settings-open-logs")
                            .label("Open logs folder")
                            .on_click(|_, _, cx| cx.dispatch_action(&crate::tray::OpenLogs)),
                    )
                    .child(
                        Button::new("settings-test-marker")
                            .label("Mark test step")
                            .on_click(cx.listener(|s, _, _, cx| s.mark_test(cx))),
                    )
                    .child(
                        Button::new("settings-device")
                            .label("Device details")
                            .on_click(cx.listener(|s, _, _, cx| {
                                s.page = Page::Device;
                                cx.notify();
                            })),
                    ),
            )
    }

    pub(in crate::ui) fn settings(&self, cx: &Context<Self>, height: Pixels) -> AnyElement {
        div()
            .flex()
            .flex_col()
            .gap_4()
            .child(self.update_settings(cx, height))
            .child(self.appearance_settings(cx))
            .child(self.diagnostic_settings(cx))
            .child(
                row()
                    .child(
                        text(format!(
                            "AttackShark X11 Windows {}",
                            env!("CARGO_PKG_VERSION")
                        ))
                        .text_size(px(12.))
                        .text_color(rgb(MUTED)),
                    )
                    .child(
                        Button::new("quit-app")
                            .label("Quit AttackShark X11 Windows")
                            .on_click(|_, _, cx| cx.dispatch_action(&crate::tray::Quit)),
                    ),
            )
            .into_any_element()
    }
}
