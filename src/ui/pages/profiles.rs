use crate::ui::*;

impl Ui {
    pub(in crate::ui) fn profiles(&self, cx: &Context<Self>) -> AnyElement {
        let mut p = panel()
            .p(px(20.))
            .gap(px(12.))
            .child(crate::ui::controls::heading(
                "layers",
                "Saved profiles",
                "LOCAL CONFIGURATIONS",
            ))
            .child(
                row()
                    .items_end()
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .flex()
                            .flex_col()
                            .gap(px(6.))
                            .child(
                                text("Profile name")
                                    .text_size(px(12.))
                                    .text_color(rgb(FROST)),
                            )
                            .child(Input::new(&self.fields[14]).aria_label("Profile name")),
                    )
                    .child(
                        Button::new("save-profile")
                            .primary()
                            .label("Save current settings")
                            .on_click(cx.listener(|s, _, _, cx| {
                                match profiles::profile_name(s.fields[14].read(cx).value().as_ref())
                                {
                                    Ok(name) => {
                                        if !s.model.valid {
                                            s.model.message =
                                                "Correct invalid settings first".into();
                                        } else if s.model.store.profiles.contains_key(&name) {
                                            s.overwrite = Some(name);
                                        } else {
                                            s.model
                                                .store
                                                .profiles
                                                .insert(name.clone(), s.model.store.config.clone());
                                            s.model.store.selected_profile = name;
                                            s.model.message = "Profile saved locally".into();
                                            s.model.persist();
                                        }
                                    }
                                    Err(error) => s.model.message = error.to_string(),
                                }
                                cx.notify();
                            })),
                    ),
            );
        if let Some(name) = &self.overwrite {
            let name = name.clone();
            p = p.child(
                row()
                    .child(text(format!("Replace profile “{name}”?")))
                    .child(
                        Button::new("overwrite-yes")
                            .label("Replace")
                            .on_click(cx.listener(move |s, _, _, cx| {
                                if !s.model.valid || s.model.store.config.validate().is_err() {
                                    s.model.message =
                                        "Correct invalid settings before replacing a saved profile"
                                            .into();
                                    cx.notify();
                                    return;
                                }
                                s.model
                                    .store
                                    .profiles
                                    .insert(name.clone(), s.model.store.config.clone());
                                s.model.store.selected_profile = name.clone();
                                s.overwrite = None;
                                s.model.persist();
                                cx.notify();
                            })),
                    )
                    .child(
                        Button::new("overwrite-no")
                            .label("Cancel")
                            .on_click(cx.listener(|s, _, _, cx| {
                                s.overwrite = None;
                                cx.notify();
                            })),
                    ),
            );
        }
        for (name, saved) in &self.model.store.profiles {
            let load = name.clone();
            let delete = name.clone();
            let selected = self.model.store.selected_profile == *name;
            p = p.child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(12.))
                    .p(px(12.))
                    .rounded(px(14.))
                    .border_1()
                    .border_color(rgba(if selected { 0xB9A5F5A6 } else { BORDER }))
                    .bg(if selected {
                        selected_fill()
                    } else {
                        recessed_fill()
                    })
                    .child(
                        Button::new(SharedString::from(format!("load-profile-{name}")))
                            .ghost()
                            .flex_1()
                            .min_w_0()
                            .h(px(64.))
                            .justify_start()
                            .child(
                                div()
                                    .flex()
                                    .flex_col()
                                    .items_start()
                                    .w_full()
                                    .gap(px(6.))
                                    .child(text(name.clone()).font_weight(FontWeight::MEDIUM))
                                    .child(
                                        mono(format!(
                                            "{} DPI · {} Hz · {} stages",
                                            saved.dpi[saved.stage],
                                            saved.polling,
                                            saved.active_stages.count_ones()
                                        ))
                                        .text_size(px(11.))
                                        .text_color(rgb(FROST)),
                                    ),
                            )
                            .on_click(cx.listener(move |s, _, w, cx| s.load_profile(&load, w, cx))),
                    )
                    .child(
                        Button::new(SharedString::from(format!("delete-{name}")))
                            .ghost()
                            .label("Delete")
                            .on_click(cx.listener(move |s, _, _, cx| {
                                s.delete = Some(delete.clone());
                                cx.notify();
                            })),
                    ),
            );
        }
        if self.model.store.profiles.is_empty() {
            p = p.child(
                text("No saved profiles yet. Save your current settings to reuse them later.")
                    .text_size(px(12.))
                    .text_color(rgb(MUTED)),
            );
        }
        if let Some(name) = &self.delete {
            let name = name.clone();
            p = p.child(
                row()
                    .child(text(format!("Delete “{name}”?")))
                    .child(
                        Button::new("delete-yes")
                            .label("Delete")
                            .on_click(cx.listener(move |s, _, _, cx| {
                                s.model.store.profiles.remove(&name);
                                if s.model.store.selected_profile == name {
                                    s.model.store.selected_profile = "Custom".into();
                                }
                                s.delete = None;
                                s.model.persist();
                                cx.notify();
                            })),
                    )
                    .child(
                        Button::new("delete-no")
                            .label("Cancel")
                            .on_click(cx.listener(|s, _, _, cx| {
                                s.delete = None;
                                cx.notify();
                            })),
                    ),
            );
        }
        let mut banks = div().flex().gap(px(8.)).w_full();
        for bank in 1..=5u8 {
            let active = self.model.store.config.profile == bank;
            let enabled = bank <= self.model.store.config.profile_count;
            banks = banks.child(
                Button::new(SharedString::from(format!("onboard-profile-{bank}")))
                    .ghost()
                    .flex_1()
                    .min_w_0()
                    .h(px(118.))
                    .p(px(8.))
                    .rounded(px(14.))
                    .border_1()
                    .border_color(rgba(BORDER))
                    .when(active, |b| {
                        b.bg(selected_fill()).border_color(rgba(0xB9A5F5A6))
                    })
                    .disabled(!enabled || self.model.status.connected.is_none())
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .items_center()
                            .gap(px(6.))
                            .child(img("ui/mouse-thumbnail.png").w(px(28.)).h(px(48.)))
                            .child(text(format!("Profile {bank}")).text_size(px(11.)))
                            .child(
                                text(if !enabled {
                                    "Not enabled"
                                } else if active {
                                    "Active"
                                } else {
                                    "Onboard"
                                })
                                .text_size(px(10.))
                                .text_color(rgb(if active { LAVENDER_HIGHLIGHT } else { MUTED })),
                            ),
                    )
                    .on_click(cx.listener(move |s, _, _, cx| {
                        s.model.request_profile(bank);
                        cx.notify();
                    })),
            );
        }
        let device_profiles=panel().child(crate::ui::controls::heading("layers","Onboard profiles","Separate from saved configurations on this PC"))
            .child(banks)
            .child(row().child(self.dropdown("device-profile",format!("Device profile {}",self.model.store.config.profile),(1..=self.model.store.config.profile_count).map(|i|format!("Device profile {i}")).collect(),cx,|s,i,_,cx|{
                s.model.request_profile(i as u8+1);cx.notify();
            })).child(self.dropdown("device-profile-count",format!("{} onboard profiles",self.model.store.config.profile_count),(1..=5).map(|i|format!("{i} onboard profiles")).collect(),cx,|s,i,_,cx|{
                let count=i as u8+1;
                if s.model.store.config.profile>count{s.model.message="Switch to a lower profile before reducing the count".into();cx.notify();return;}
                s.model.store.config.profile_count=count;s.discrete(cx);
            })))
            .child(row().justify_start().child(Button::new("read-device-settings").label("Read current mouse settings").disabled(self.model.status.connected.is_none()).on_click(cx.listener(|s,_,_,cx|{s.model.request_read();cx.notify();})))
                .child(Button::new("initialize-device-profile").label("Initialize current device profile").disabled(self.model.status.connected.is_none()).on_click(cx.listener(|s,_,w,cx|{
                    if s.model.initialize_profile() {s.sync_fields(w,cx);s.sync_macro_fields(w,cx);}
                    cx.notify();
                }))))
            .child(text("Initialize replaces this device profile's settings and button assignments with defaults.").text_size(px(12.)).text_color(rgb(CAUTION)));
        div()
            .flex()
            .flex_col()
            .gap_4()
            .child(device_profiles)
            .child(p)
            .into_any_element()
    }
}
