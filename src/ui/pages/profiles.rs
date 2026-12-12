use crate::ui::controls::{heading, icon};
use crate::ui::*;
use gpui_kit::component::scroll::ScrollableElement;

fn note(value: impl Into<SharedString>) -> Label {
    text(value).text_size(px(11.)).text_color(rgb(FROST))
}
fn summary(c: &Config) -> String {
    format!(
        "{} DPI   ·   {} Hz   ·   {} macros",
        c.dpi[c.stage],
        c.polling,
        c.macros.len()
    )
}

impl Ui {
    fn clear_profile_form(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        self.rename_profile = None;
        self.overwrite = None;
        self.delete = None;
        self.fields[14].update(cx, |f, cx| f.set_value("", w, cx));
        cx.notify();
    }
    fn save_local(&mut self, replace: bool, w: &mut Window, cx: &mut Context<Self>) {
        let raw = self.fields[14].read(cx).value().to_string();
        let requested = if replace {
            self.overwrite.as_deref().unwrap_or("")
        } else {
            raw.as_str()
        };
        let name = match profiles::profile_name(requested) {
            Ok(name) => name,
            Err(e) => {
                self.model.message = e.to_string();
                cx.notify();
                return;
            }
        };
        let store = &mut self.model.store;
        if let Some(old) = &self.rename_profile {
            if name != *old && store.profiles.contains_key(&name) {
                self.model.message = "That profile name is already in use".into();
                cx.notify();
                return;
            }
            let Some(saved) = store.profiles.remove(old) else {
                return;
            };
            store.profiles.insert(name.clone(), saved);
            if store.selected_profile == *old {
                store.selected_profile = name;
            }
            self.model.message = "Profile renamed".into();
        } else {
            if !self.model.valid || store.config.validate().is_err() {
                self.model.message = "Correct invalid settings before saving".into();
                cx.notify();
                return;
            }
            if !replace && store.profiles.contains_key(&name) {
                self.overwrite = Some(name);
                self.delete = None;
                cx.notify();
                return;
            }
            store.profiles.insert(name.clone(), store.config.clone());
            store.selected_profile = name;
            self.model.message = "Profile saved locally".into();
        }
        self.clear_profile_form(w, cx);
        self.model.persist();
    }
    fn duplicate_profile(&mut self, name: &str, cx: &mut Context<Self>) {
        let Some(saved) = self.model.store.profiles.get(name).cloned() else {
            return;
        };
        let mut n = 1;
        loop {
            let suffix = if n == 1 {
                " copy".into()
            } else {
                format!(" copy {n}")
            };
            let mut base = name.to_string();
            while base.len() + suffix.len() > 64 {
                base.pop();
            }
            let candidate = format!("{base}{suffix}");
            if !self.model.store.profiles.contains_key(&candidate) {
                self.model.store.profiles.insert(candidate, saved);
                break;
            }
            n += 1;
        }
        self.model.message = "Profile duplicated".into();
        self.model.persist();
        cx.notify();
    }
    fn profile_actions(&self, name: &str, cx: &Context<Self>) -> AnyElement {
        let weak = cx.entity().downgrade();
        let name = name.to_owned();
        Button::new(SharedString::from(format!("profile-options-{name}")))
            .ghost()
            .child(icon("ellipsis", 17.))
            .accessibility_label(format!("Manage {name}"))
            .dropdown_menu(move |mut menu, _, _| {
                for action in [
                    "Rename",
                    "Duplicate",
                    "Replace with current settings",
                    "Delete",
                ] {
                    let name = name.clone();
                    let weak = weak.clone();
                    menu = menu.item(PopupMenuItem::new(action).on_click(move |_, w, cx| {
                        let _ = weak.update(cx, |s, cx| {
                            s.clear_profile_form(w, cx);
                            match action {
                                "Rename" => {
                                    s.rename_profile = Some(name.clone());
                                    s.fields[14]
                                        .update(cx, |f, cx| f.set_value(name.clone(), w, cx));
                                }
                                "Duplicate" => s.duplicate_profile(&name, cx),
                                "Delete" => s.delete = Some(name.clone()),
                                _ => s.overwrite = Some(name.clone()),
                            }
                            cx.notify();
                        });
                    }));
                }
                menu
            })
            .into_any_element()
    }

    pub(in crate::ui) fn profiles(&self, cx: &Context<Self>) -> AnyElement {
        let store = &self.model.store;
        let renaming = self.rename_profile.is_some();
        let mut form = row()
            .gap(px(10.))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .gap(px(5.))
                    .child(note(if renaming { "New name" } else { "Profile name" }))
                    .child(Input::new(&self.fields[14]).aria_label("Profile name")),
            )
            .items_end()
            .child(
                Button::new("save-profile")
                    .primary()
                    .label(if renaming {
                        "Rename"
                    } else {
                        "Save current settings"
                    })
                    .on_click(cx.listener(|s, _, w, cx| s.save_local(false, w, cx))),
            );
        if renaming {
            form = form.child(
                Button::new("cancel-rename")
                    .ghost()
                    .label("Cancel")
                    .on_click(cx.listener(|s, _, w, cx| s.clear_profile_form(w, cx))),
            );
        }
        let mut local = panel()
            .gap(px(12.))
            .child(
                row()
                    .child(heading("layers", "Saved profiles", "ON THIS PC"))
                    .child(note(summary(&store.config))),
            )
            .child(form);
        if let Some(name) = &self.overwrite {
            local = local.child(
                row()
                    .child(text(format!("Replace “{name}” with the current settings?")).truncate())
                    .child(
                        Button::new("overwrite-yes")
                            .label("Replace")
                            .on_click(cx.listener(|s, _, w, cx| s.save_local(true, w, cx))),
                    )
                    .child(
                        Button::new("overwrite-no")
                            .ghost()
                            .label("Cancel")
                            .on_click(cx.listener(|s, _, _, cx| {
                                s.overwrite = None;
                                cx.notify();
                            })),
                    ),
            );
        }
        let mut list = div()
            .id("profile-list")
            .max_h(px(230.))
            .overflow_y_scrollbar()
            .flex()
            .flex_col()
            .gap(px(6.));
        for (name, saved) in &store.profiles {
            let active = store.selected_profile == *name;
            let load = name.clone();
            let mut card = row()
                .h(px(62.))
                .flex_shrink_0()
                .px(px(12.))
                .rounded(px(12.))
                .border_1()
                .border_color(rgba(BORDER))
                .bg(recessed_fill())
                .when(active, |r| {
                    r.bg(selected_fill()).border_color(rgb(LAVENDER_DEEP))
                })
                .child(icon("layers", 17.).text_color(rgb(if active { LAVENDER } else { FROST })))
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .flex()
                        .flex_col()
                        .gap(px(3.))
                        .child(
                            text(name.clone())
                                .truncate()
                                .font_weight(FontWeight::SEMIBOLD),
                        )
                        .child(note(summary(saved))),
                );
            if self.delete.as_ref() == Some(name) {
                card =
                    card.child(note("Delete this copy?"))
                        .child(
                            Button::new("delete-yes")
                                .label("Delete")
                                .on_click(cx.listener(move |s, _, w, cx| {
                                    s.model.store.profiles.remove(&load);
                                    if s.model.store.selected_profile == load {
                                        s.model.store.selected_profile = "Custom".into();
                                    }
                                    s.clear_profile_form(w, cx);
                                    s.model.message =
                                        "Profile deleted · current settings kept".into();
                                    s.model.persist();
                                })),
                        )
                        .child(Button::new("delete-no").ghost().label("Cancel").on_click(
                            cx.listener(|s, _, _, cx| {
                                s.delete = None;
                                cx.notify();
                            }),
                        ));
            } else {
                card = card
                    .child(
                        Button::new(SharedString::from(format!("load-profile-{name}")))
                            .ghost()
                            .label(if active { "Active" } else { "Apply" })
                            .on_click(cx.listener(move |s, _, w, cx| s.load_profile(&load, w, cx))),
                    )
                    .child(self.profile_actions(name, cx));
            }
            list = list.child(card);
        }
        if store.profiles.is_empty() {
            local=local.child(note("Save a copy of your settings, assignments and macro library. You can switch back to it anytime."));
        } else {
            local = local.child(list);
        }
        let mut presets = row().gap(px(8.));
        for (i, name) in PRESETS.iter().copied().enumerate() {
            presets = presets.child(
                Button::new(("preset", i))
                    .ghost()
                    .flex_1()
                    .min_w_0()
                    .h(px(48.))
                    .rounded(px(10.))
                    .bg(recessed_fill())
                    .when(store.selected_profile == name, |b| b.bg(selected_fill()))
                    .child(text(name).text_size(px(12.)))
                    .on_click(cx.listener(move |s, _, w, cx| s.load_profile(name, w, cx))),
            );
        }
        local = local
            .child(note("Presets keep your buttons and macros"))
            .child(presets);
        let bank = store.config.profile;
        let count = store.config.profile_count;
        let busy = self.model.status.connected.is_none()
            || self.model.in_flight.is_some()
            || self.model.device.is_reading()
            || self.model.dirty_at.is_some();
        let mut banks = div().flex().gap(px(8.)).w_full();
        for i in 1..=5u8 {
            let active = i == bank;
            banks = banks.child(
                Button::new(SharedString::from(format!("onboard-profile-{i}")))
                    .ghost()
                    .flex_1()
                    .min_w_0()
                    .h(px(78.))
                    .p(px(8.))
                    .rounded(px(12.))
                    .border_1()
                    .border_color(rgba(BORDER))
                    .bg(recessed_fill())
                    .when(active, |b| {
                        b.bg(selected_fill()).border_color(rgb(LAVENDER_DEEP))
                    })
                    .disabled(i > count || busy || active)
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(8.))
                            .child(img("ui/mouse-thumbnail.png").w(px(21.)).h(px(38.)))
                            .child(
                                div()
                                    .flex()
                                    .flex_col()
                                    .items_start()
                                    .gap(px(4.))
                                    .child(text(format!("Slot {i}")))
                                    .child(
                                        note(if i > count {
                                            "Disabled"
                                        } else if self.model.status.connected.is_none() {
                                            "Offline"
                                        } else if active {
                                            "Selected"
                                        } else if busy {
                                            "Syncing"
                                        } else {
                                            "Switch"
                                        })
                                        .text_size(px(10.)),
                                    ),
                            ),
                    )
                    .on_click(cx.listener(move |s, _, _, cx| {
                        s.initialize_bank = None;
                        s.model.request_profile(i);
                        cx.notify();
                    })),
            );
        }
        let mut device = panel()
            .gap(px(12.))
            .child(
                row()
                    .child(heading("chip", "Onboard profiles", "STORED ON THE X11"))
                    .child(self.dropdown(
                        "device-profile-count",
                        format!("{count} enabled"),
                        (1..=5).map(|n| format!("{n} enabled")).collect(),
                        cx,
                        |s, i, _, cx| {
                            let count = i as u8 + 1;
                            s.initialize_bank = None;
                            if s.model.status.connected.is_none()
                                || s.model.in_flight.is_some()
                                || s.model.device.is_reading()
                            {
                                s.model.message =
                                    "Connect the mouse and wait for sync before changing slots"
                                        .into();
                            } else if s.model.store.config.profile > count {
                                s.model.message =
                                    "Switch to a lower slot before reducing the count".into();
                            } else if count != s.model.store.config.profile_count {
                                s.model.store.config.profile_count = count;
                                s.discrete(cx);
                            }
                            cx.notify();
                        },
                    )),
            )
            .child(banks);
        if self.initialize_bank == Some(bank) {
            device = device.child(
                row()
                    .child(
                        note(format!(
                            "Replace settings and buttons in slot {bank} with defaults?"
                        ))
                        .text_color(rgb(CAUTION)),
                    )
                    .child(
                        Button::new("initialize-confirm")
                            .label("Reset slot")
                            .disabled(busy)
                            .on_click(cx.listener(move |s, _, w, cx| {
                                if s.model.store.config.profile == bank
                                    && s.model.initialize_profile()
                                {
                                    s.sync_fields(w, cx);
                                    s.sync_macro_fields(w, cx);
                                }
                                s.initialize_bank = None;
                                cx.notify();
                            })),
                    )
                    .child(
                        Button::new("initialize-cancel")
                            .ghost()
                            .label("Cancel")
                            .on_click(cx.listener(|s, _, _, cx| {
                                s.initialize_bank = None;
                                cx.notify();
                            })),
                    ),
            );
        } else {
            device = device.child(
                row()
                    .child(
                        Button::new("read-device-settings")
                            .label("Read mouse settings")
                            .disabled(busy)
                            .on_click(cx.listener(|s, _, _, cx| {
                                s.model.request_read();
                                cx.notify();
                            })),
                    )
                    .child(
                        Button::new("initialize-device-profile")
                            .ghost()
                            .label(format!("Reset slot {bank}…"))
                            .disabled(busy)
                            .on_click(cx.listener(move |s, _, _, cx| {
                                s.initialize_bank = Some(bank);
                                cx.notify();
                            })),
                    ),
            );
        }
        div()
            .flex()
            .flex_col()
            .gap(px(14.))
            .child(local)
            .child(device)
            .into_any_element()
    }
}
