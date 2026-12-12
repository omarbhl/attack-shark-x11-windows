//! Overview sensitivity, tracking, power and persistent device status.
use crate::ui::controls::{heading, icon};
use crate::ui::*;

impl Ui {
    fn mouse_preview(&self, height: f32, cx: &Context<Self>) -> Div {
        let weak = cx.entity().downgrade();
        div()
            .w_full()
            .h(px(height))
            .flex_shrink_0()
            .relative()
            .child(
                img(if self.model.store.mouse_image == 0 {
                    "ui/mouse-outline-white.png"
                } else {
                    "ui/mouse-outline.png"
                })
                .absolute()
                .left(relative(0.5))
                .ml(px(-80.))
                .top(px(20.))
                .w(px(160.))
                .h(px((height - 40.).clamp(180., 330.)))
                .object_fit(ObjectFit::Contain),
            )
            .child(
                Button::new("mouse-artwork-selector")
                    .ghost()
                    .absolute()
                    .inset_0()
                    .p_0()
                    .bg(rgba(0x00000000))
                    .accessibility_label("Change mouse color")
                    .tooltip("Click to choose white or black")
                    .w_full()
                    .h_full()
                    .dropdown_menu(move |mut menu, _, _| {
                        for (id, label, _) in MOUSE_IMAGES {
                            let weak = weak.clone();
                            menu =
                                menu.item(PopupMenuItem::new(label).on_click(move |_, _, cx| {
                                    let _ = weak.update(cx, |s, cx| {
                                        s.model.store.mouse_image = id;
                                        s.model.persist();
                                        cx.notify();
                                    });
                                }));
                        }
                        menu
                    }),
            )
    }

    pub(in crate::ui) fn sensitivity_controls(
        &self,
        cx: &Context<Self>,
        compact: bool,
    ) -> Stateful<Div> {
        let c = &self.model.store.config;
        let editing = self.dpi_editor;
        let enabled = c.active_stages & (1 << editing) != 0;
        let mut stages = div().flex().gap(px(if compact { 4. } else { 8. })).w_full();
        for index in 0..8 {
            let active = c.active_stages & (1 << index) != 0;
            stages = stages.child(
                Button::new(SharedString::from(format!("dpi-slot-{index}")))
                    .ghost()
                    .flex_1()
                    .min_w_0()
                    .h(px(64.))
                    .px_1()
                    .rounded(px(8.))
                    .border_1()
                    .border_color(rgba(BORDER))
                    .when(index == editing, |b| {
                        b.bg(selected_fill()).border_color(rgba(0xB9A5F5A6))
                    })
                    .accessibility_label(format!(
                        "Edit stage {}: {} DPI{}{}",
                        index + 1,
                        c.dpi[index],
                        if active { "" } else { " disabled" },
                        if index == c.stage { " current" } else { "" }
                    ))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .items_center()
                            .justify_center()
                            .gap_1()
                            .child(text((index + 1).to_string()).text_size(px(11.)).text_color(
                                rgb(if index == editing {
                                    LAVENDER_HIGHLIGHT
                                } else {
                                    INK
                                }),
                            ))
                            .child(
                                mono(if active {
                                    c.dpi[index].to_string()
                                } else {
                                    "Off".into()
                                })
                                .text_size(px(if compact { 11. } else { 12. }))
                                .text_color(rgb(
                                    if index == editing {
                                        LAVENDER_HIGHLIGHT
                                    } else {
                                        INK
                                    },
                                )),
                            )
                            .child(
                                div()
                                    .size(px(7.))
                                    .rounded_full()
                                    .border_1()
                                    .border_color(rgb(if index == editing {
                                        LAVENDER
                                    } else {
                                        SILVER
                                    }))
                                    .when(index == editing, |s| s.bg(rgb(LAVENDER))),
                            ),
                    )
                    .on_click(cx.listener(move |s, _, _, cx| {
                        s.dpi_editor = index;
                        if s.model.store.config.active_stages & (1 << index) != 0 {
                            s.model.select_stage(index);
                            cx.notify();
                        } else {
                            cx.notify();
                        }
                    })),
            );
        }
        let dial_size = if compact { 112. } else { 144. };
        let dial = div()
            .w(px(if compact { 116. } else { 172. }))
            .flex_shrink_0()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap_2()
            .child(
                div()
                    .size(px(dial_size))
                    .relative()
                    .flex()
                    .flex_col()
                    .items_center()
                    .justify_center()
                    .gap_1()
                    .child(img("ui/dpi-dial.png").absolute().size_full())
                    .child(
                        svg()
                            .path("attackshark-x11-windows-white.svg")
                            .w(px(45.))
                            .h(px(32.))
                            .text_color(rgb(SNOW)),
                    )
                    .child(
                        mono(if enabled {
                            c.dpi[editing].to_string()
                        } else {
                            "Off".into()
                        })
                        .relative()
                        .text_size(px(if compact { 22. } else { 28. }))
                        .font_weight(FontWeight::SEMIBOLD),
                    )
                    .child(
                        text("DPI")
                            .relative()
                            .text_size(px(12.))
                            .text_color(rgb(FROST)),
                    ),
            )
            .child(
                div()
                    .w(px(dial_size - 14.))
                    .flex()
                    .justify_between()
                    .child(
                        Button::new("dpi-minus")
                            .ghost()
                            .rounded_full()
                            .w(px(36.))
                            .h(px(32.))
                            .border_1()
                            .border_color(rgba(BORDER_HIGHLIGHT))
                            .bg(glass_fill())
                            .label("−")
                            .accessibility_label("Decrease selected stage DPI")
                            .on_click(cx.listener(|s, _, w, cx| s.step_selected_dpi(false, w, cx))),
                    )
                    .child(
                        Button::new("dpi-plus")
                            .ghost()
                            .rounded_full()
                            .w(px(36.))
                            .h(px(25.))
                            .border_1()
                            .border_color(rgba(BORDER_HIGHLIGHT))
                            .bg(glass_fill())
                            .label("+")
                            .accessibility_label("Increase selected stage DPI")
                            .on_click(cx.listener(|s, _, w, cx| s.step_selected_dpi(true, w, cx))),
                    ),
            );
        let editor = div()
            .flex_1()
            .min_w_0()
            .flex()
            .flex_col()
            .justify_between()
            .gap_3()
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(icon("layers", 18.))
                    .child(text("DPI STAGES (8)").text_size(px(11.))),
            )
            .child(stages)
            .child(
                row()
                    .gap_3()
                    .child(text("DPI").text_size(px(12.)))
                    .child(
                        div().flex_1().min_w_0().child(
                            Slider::new(&self.dpi_slider).accessibility_label(
                                "Selected stage sensitivity · 50 to 25,000 DPI",
                            ),
                        ),
                    )
                    .child(
                        div()
                            .w(px(if compact { 86. } else { 98. }))
                            .h(px(32.))
                            .flex_shrink_0()
                            .flex()
                            .items_center()
                            .rounded(px(9.))
                            .border_1()
                            .border_color(rgba(BORDER_HIGHLIGHT))
                            .bg(rgba(0x14171D80))
                            .child(
                                div().flex_1().min_w_0().child(
                                    Input::new(&self.fields[editing])
                                        .appearance(false)
                                        .aria_label(format!("Stage {} DPI", editing + 1)),
                                ),
                            )
                            .child(
                                div()
                                    .w(px(20.))
                                    .h_full()
                                    .flex()
                                    .flex_col()
                                    .child(
                                        Button::new("dpi-field-up")
                                            .ghost()
                                            .p_0()
                                            .h(px(16.))
                                            .w_full()
                                            .label("⌃")
                                            .accessibility_label("Increase DPI")
                                            .on_click(cx.listener(|s, _, w, cx| {
                                                s.step_selected_dpi(true, w, cx)
                                            })),
                                    )
                                    .child(
                                        Button::new("dpi-field-down")
                                            .ghost()
                                            .p_0()
                                            .h(px(16.))
                                            .w_full()
                                            .label("⌄")
                                            .accessibility_label("Decrease DPI")
                                            .on_click(cx.listener(|s, _, w, cx| {
                                                s.step_selected_dpi(false, w, cx)
                                            })),
                                    ),
                            ),
                    ),
            )
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap_2()
                    .child(text("Stage color").text_size(px(12.)))
                    .child(
                        ColorPicker::new(&self.stage_pickers[editing])
                            .accessibility_label(format!("Stage {} indicator color", editing + 1)),
                    )
                    .child(div().flex_1())
                    .child(text("Stage enabled").text_size(px(12.)))
                    .child(
                        Switch::new("edited-stage-enabled")
                            .checked(enabled)
                            .accessibility_label(format!("Enable stage {}", editing + 1))
                            .on_click(cx.listener(move |s, value, window, cx| {
                                let mask = if *value {
                                    s.model.store.config.active_stages | (1 << editing)
                                } else {
                                    s.model.store.config.active_stages & !(1 << editing)
                                };
                                if mask == 0 {
                                    s.model.message = "Keep at least one DPI stage enabled".into();
                                    cx.notify();
                                    return;
                                }
                                if *value && s.model.store.config.dpi[editing] == 0 {
                                    s.model.store.config.dpi[editing] = 50;
                                    s.fields[editing]
                                        .update(cx, |field, cx| field.set_value("50", window, cx));
                                }
                                s.model.store.config.active_stages = mask;
                                if mask & (1 << s.model.store.config.stage) == 0 {
                                    s.model.store.config.stage = mask.trailing_zeros() as usize;
                                }
                                s.discrete(cx);
                            })),
                    )
                    .child(self.dropdown(
                        "dpi-indicator",
                        ["Blink", "Static", "Disabled"][(c.indicator - 1) as usize].into(),
                        vec!["Blink".into(), "Static".into(), "Disabled".into()],
                        cx,
                        |s, i, _, cx| {
                            s.model.store.config.indicator = i as u8 + 1;
                            s.discrete(cx);
                        },
                    )),
            );
        panel()
            .id("sensitivity-panel")
            .p_5()
            .gap_3()
            .child(
                div()
                    .h(px(38.))
                    .flex()
                    .items_center()
                    .justify_between()
                    .border_b_1()
                    .border_color(rgba(BORDER))
                    .child(heading(
                        "target",
                        "DPI & Sensitivity",
                        "Pointer resolution control",
                    ))
                    .when(!compact, |s| {
                        s.child(
                            text("50–10,000: step 50 / 100 above 10,000")
                                .text_size(px(10.))
                                .text_color(rgb(MUTED)),
                        )
                    }),
            )
            .child(
                div()
                    .h(px(if compact { 236. } else { 196. }))
                    .flex()
                    .items_center()
                    .gap_4()
                    .child(dial)
                    .child(editor.h_full()),
            )
    }

    pub(in crate::ui) fn response_controls(&self, cx: &Context<Self>) -> Stateful<Div> {
        panel()
            .id("response-panel")
            .p_5()
            .gap_4()
            .min_h(px(248.))
            .child(heading(
                "wave",
                "Response & Tracking",
                "Pointer response & stability",
            ))
            .child(
                div()
                    .flex()
                    .items_end()
                    .gap_4()
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .flex()
                            .flex_col()
                            .gap_2()
                            .child(text("Polling Rate (Hz)").text_size(px(11.)))
                            .child(self.polling_rates(cx)),
                    )
                    .child(
                        div()
                            .w(px(104.))
                            .flex_shrink_0()
                            .min_w_0()
                            .flex()
                            .flex_col()
                            .gap_2()
                            .border_l_1()
                            .border_color(rgba(BORDER))
                            .pl_4()
                            .child(text("Debounce Time").text_size(px(11.)))
                            .child(self.dropdown(
                                "debounce-time",
                                format!("{} ms", self.model.store.config.debounce),
                                (4..=50).step_by(2).map(|v| format!("{v} ms")).collect(),
                                cx,
                                |s, i, w, cx| {
                                    s.fields[8].update(cx, |field, cx| {
                                        field.set_value((4 + i * 2).to_string(), w, cx)
                                    });
                                    s.read_field(8, cx);
                                    s.model.edit_delay = std::time::Duration::from_millis(180);
                                    cx.notify();
                                },
                            )),
                    ),
            )
            .child(
                div()
                    .flex()
                    .gap_4()
                    .border_t_1()
                    .border_color(rgba(BORDER))
                    .pt_3()
                    .child(div().flex_1().min_w_0().child(self.toggle(
                        "angle",
                        "Angle Snapping",
                        self.model.store.config.angle_snap,
                        cx,
                        |c, v| c.angle_snap = *v,
                    )))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .border_l_1()
                            .border_color(rgba(BORDER))
                            .pl_4()
                            .child(self.toggle(
                                "ripple",
                                "Ripple Control",
                                self.model.store.config.ripple,
                                cx,
                                |c, v| c.ripple = *v,
                            )),
                    ),
            )
    }
    fn power_controls(&self, cx: &Context<Self>) -> Stateful<Div> {
        panel()
            .id("power-panel")
            .p_5()
            .gap_4()
            .h_full()
            .min_h(px(248.))
            .child(heading("battery", "Power Saving", "Idle time before sleep"))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_4()
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .flex()
                            .items_center()
                            .gap_3()
                            .child(text("Sleep").text_size(px(12.)))
                            .child(div().flex_1().child(self.dropdown(
                                "sleep-duration",
                                format!("{} min", self.model.store.config.sleep),
                                (1..=60).map(|v| format!("{} min", v as f32 / 2.)).collect(),
                                cx,
                                |s, i, w, cx| {
                                    s.fields[9].update(cx, |f, cx| {
                                        f.set_value(((i + 1) as f32 / 2.).to_string(), w, cx)
                                    });
                                    s.read_field(9, cx);
                                    cx.notify();
                                },
                            ))),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .flex()
                            .items_center()
                            .gap_3()
                            .child(text("Deep Sleep").text_size(px(12.)))
                            .child(div().flex_1().child(self.dropdown(
                                "deep-sleep-duration",
                                format!("{} min", self.model.store.config.deep_sleep),
                                (1..=60).map(|v| format!("{v} min")).collect(),
                                cx,
                                |s, i, w, cx| {
                                    s.fields[10].update(cx, |f, cx| {
                                        f.set_value((i + 1).to_string(), w, cx)
                                    });
                                    s.read_field(10, cx);
                                    cx.notify();
                                },
                            ))),
                    ),
            )
    }

    pub(in crate::ui) fn battery_summary(&self) -> Div {
        let fresh = self.model.status.connected.is_some()
            && self
                .model
                .status
                .battery_seen
                .is_some_and(|at| at.elapsed().as_secs() < 60);
        let percent = self.model.status.battery.filter(|_| fresh);
        panel()
            .h(px(104.))
            .justify_between()
            .p_4()
            .gap_2()
            .flex_shrink_0()
            .child(
                row()
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_2()
                            .child(
                                crate::ui::battery::BatteryVisual::from_status(&self.model.status)
                                    .render(28.),
                            )
                            .child(text("Battery")),
                    )
                    .child(
                        mono(percent.map(|p| format!("{p}%")).unwrap_or("—".into()))
                            .text_size(px(20.))
                            .text_color(rgb(self.battery_color())),
                    ),
            )
            .child(
                div().h(px(5.)).rounded_full().bg(rgba(0xC7CDD435)).child(
                    div()
                        .h_full()
                        .w(relative(percent.unwrap_or(0) as f32 / 100.))
                        .rounded_full()
                        .bg(rgb(self.battery_color())),
                ),
            )
            .child(
                text(if !fresh {
                    "Waiting for telemetry"
                } else {
                    match self.model.status.battery_state {
                        Some(3) => "Charging",
                        Some(2) => "Fully charged",
                        Some(1) => "Discharging",
                        _ => "Charge state unknown",
                    }
                })
                .text_size(px(12.))
                .text_color(rgb(MUTED)),
            )
    }

    pub(in crate::ui) fn device_rail(&self, cx: &Context<Self>, compact: bool, height: f32) -> Div {
        div()
            .w(px(if compact { 180. } else { 260. }))
            .flex_shrink_0()
            .h_full()
            .pt_4()
            .flex()
            .flex_col()
            .gap(px(16.))
            .child(self.mouse_preview((height - 398.).clamp(180., 370.), cx))
            .child(self.battery_summary())
            .when(self.page != Page::Overview, |rail| {
                rail.child(
                    panel()
                        .flex_shrink_0()
                        .h(px(90.))
                        .p_4()
                        .justify_center()
                        .child(self.profile_menu("overview-profile", cx)),
                )
            })
    }
    pub(in crate::ui) fn overview(&self, cx: &Context<Self>, compact: bool) -> AnyElement {
        div()
            .flex()
            .flex_col()
            .gap_4()
            .child(self.sensitivity_controls(cx, compact))
            .child(
                div()
                    .flex()
                    .items_stretch()
                    .gap_4()
                    .when(compact, |d| d.flex_col())
                    .child(
                        div()
                            .min_w_0()
                            .when(!compact, |d| d.w(relative(0.60)))
                            .when(compact, |d| d.w_full())
                            .child(self.response_controls(cx)),
                    )
                    .child(div().flex_1().min_w_0().child(self.power_controls(cx))),
            )
            .into_any_element()
    }
}
