use crate::ui::controls::heading;
use crate::ui::*;

impl Ui {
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

    pub(in crate::ui) fn settings(&self, cx: &Context<Self>) -> AnyElement {
        div()
            .flex()
            .flex_col()
            .gap_4()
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
