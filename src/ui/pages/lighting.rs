//! Mouse lighting editor; shared subscriptions and sync remain in UI state.
use crate::ui::controls::heading;
use crate::ui::*;

impl Ui {
    pub(in crate::ui) fn lighting_controls(&self, cx: &Context<Self>) -> Div {
        let c = &self.model.store.config;

        panel()
            .p_4()
            .gap_3()
            .child(
                row()
                    .child(text("All lights off").text_size(px(14.)))
                    .child(
                        Switch::new("all-lights-off")
                            .checked(c.mode == 0 && c.indicator == 3)
                            .accessibility_label("Turn off all mouse lighting")
                            .on_click(cx.listener(|s, off: &bool, _, cx| {
                                s.model.set_lighting_enabled(!*off);
                                s.discrete(cx);
                            })),
                    ),
            )
            .child(
                row()
                    .child(heading("sun", "Lighting", ""))
                    .child(self.dropdown(
                        "effect",
                        MODES[c.mode].into(),
                        MODES.iter().map(|s| s.to_string()).collect(),
                        cx,
                        |s, i, _, cx| {
                            s.model.store.config.mode = i;
                            s.discrete(cx);
                        },
                    )),
            )
            .child(
                row()
                    .child(
                        div()
                            .flex_1()
                            .flex()
                            .flex_col()
                            .gap_2()
                            .child(
                                text(format!("Brightness · {} / 8", c.brightness))
                                    .text_size(px(12.)),
                            )
                            .child(
                                Slider::new(&self.brightness_slider)
                                    .accessibility_label("Lighting brightness"),
                            ),
                    )
                    .child(div().w(px(130.)).child(self.field(11, "Speed · 1–5"))),
            )
            .child(
                div()
                    .flex()
                    .gap_3()
                    .items_end()
                    .child(div().flex_1().child(self.field(13, "Color · hex")))
                    .child(
                        ColorPicker::new(&self.color_picker)
                            .label("Choose color")
                            .accessibility_label("Lighting color picker"),
                    )
                    .child(div().w(px(130.)).child(self.field(12, "Brightness · 1–8"))),
            )
    }
}
