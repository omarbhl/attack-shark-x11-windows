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
        let mut colors = row().gap(px(10.));
        for (i, (name, example)) in [
            ("Normal · 21–100%", "87%"),
            ("Low · 6–20%", "15%"),
            ("Critical · 0–5%", "4%"),
            ("Charging", "63%"),
        ]
        .into_iter()
        .enumerate()
        {
            colors = colors.child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .p_3()
                    .rounded(px(12.))
                    .bg(recessed_fill())
                    .child(text(name).text_size(px(12.)).text_color(rgb(FROST)))
                    .child(
                        row()
                            .child(
                                text(example)
                                    .font_family(MONO_FONT)
                                    .text_size(px(18.))
                                    .text_color(rgb(self.model.store.tray_colors[i])),
                            )
                            .child(
                                ColorPicker::new(&self.tray_pickers[i]).accessibility_label(name),
                            ),
                    ),
            );
        }
        let reset = Button::new("reset-tray-colors")
            .ghost()
            .label("Reset colors")
            .on_click(cx.listener(|s, _, w, cx| {
                s.model.store.tray_colors = crate::profiles::TRAY_COLORS;
                for (picker, color) in s.tray_pickers.iter().zip(crate::profiles::TRAY_COLORS) {
                    picker.update(cx, |p, cx| p.set_value(rgb(color), w, cx));
                }
                s.model.persist();
                cx.defer(crate::tray::refresh);
                cx.notify();
            }));
        panel()
            .child(heading("battery", "Tray behavior", ""))
            .child(
                row()
                    .child(preference(
                        "Battery number icon",
                        "Show the battery percentage instead of the shark icon.",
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
            .child(row()
                .child(preference("Battery colors","Applies to the shark ring, numeric tray icon and popup percentage."))
                .child(reset))
            .child(colors)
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
