//! Existing background/startup preferences and live tray status.
use crate::ui::controls::heading;
use crate::ui::*;

fn preference(title: &str, description: &str) -> Div {
    div()
        .flex_1()
        .min_w_0()
        .flex()
        .flex_col()
        .gap_1()
        .child(text(title.to_owned()))
        .child(
            text(description.to_owned())
                .text_size(px(12.))
                .text_color(rgb(MUTED)),
        )
}

impl Ui {
    pub(in crate::ui) fn tray_icon_settings(&self, cx: &Context<Self>) -> Div {
        let autorun = Switch::new("autorun")
            .accessibility_label("Start with Windows")
            .checked(self.model.autorun)
            .on_click(cx.listener(|s, _, _, cx| {
                s.model.toggle_autorun();
                cx.notify();
            }));
        let close_to_tray = Switch::new("close-tray")
            .accessibility_label("Close window to tray")
            .checked(self.model.store.close_to_tray)
            .on_click(cx.listener(|s, value, _, cx| {
                s.model.store.close_to_tray = *value;
                s.model.persist();
                cx.notify();
            }));
        panel()
            .child(heading("battery", "Tray behavior", ""))
            .child(
                row()
                    .child(preference(
                        "Battery number icon",
                        "On: show the battery percentage. Off: show the AttackShark X11 Windows logo.",
                    ))
                    .child(
                        Switch::new("numeric-tray-icon")
                            .accessibility_label("Battery number icon")
                            .checked(self.model.store.numeric_tray_icon)
                            .on_click(cx.listener(|s, value, _, cx| {
                                s.model.store.numeric_tray_icon = *value;
                                s.model.persist();
                                cx.defer(|cx| crate::tray::refresh(cx));
                                cx.notify();
                            })),
                    ),
            )
            .child(
                row()
                    .child(preference(
                        "Start with Windows",
                        "Launch quietly in the system tray when you sign in.",
                    ))
                    .child(autorun),
            )
            .child(
                row()
                    .child(preference(
                        "Close window to tray",
                        "Keep AttackShark X11 Windows running after closing the window.",
                    ))
                    .child(close_to_tray),
            )
            .child(self.battery_summary())
            .child(text("The tray icon follows battery level and connection state. Left-click or right-click opens quick controls.").text_size(px(12.)).text_color(rgb(MUTED)))
    }
}
