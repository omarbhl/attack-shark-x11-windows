//! Macro studio: persistent library, editable sequence and supported onboard playback.
use crate::ui::controls::icon;
use crate::ui::macro_editor::{encoded_bytes, key_name};
use crate::ui::*;
use gpui_kit::component::scroll::ScrollableElement;

fn tool(id: impl Into<ElementId>, symbol: &str, label: &str) -> Button {
    Button::new(id)
        .ghost()
        .h(px(30.))
        .px(px(9.))
        .rounded(px(9.))
        .accessibility_label(label.to_owned())
        .tooltip(label.to_owned())
        .child(icon(symbol, 15.))
}
fn caption(label: &str) -> Label {
    text(label.to_owned())
        .text_size(px(11.))
        .text_color(rgb(FROST))
}
fn well() -> Div {
    div()
        .flex()
        .items_center()
        .gap(px(8.))
        .px(px(10.))
        .h(px(32.))
        .rounded(px(9.))
        .bg(recessed_fill())
        .border_1()
        .border_color(rgba(0xE0E4EB12))
}

impl Ui {
    fn macro_library(&self, compact: bool, cx: &Context<Self>) -> Div {
        let search = self.macro_search.read(cx).value().to_lowercase();
        let mut entries = div()
            .id("macro-library-scroll")
            .flex_1()
            .min_h_0()
            .flex()
            .flex_col()
            .gap(px(8.))
            .overflow_y_scrollbar();
        let mut count = 0;
        for (index, m) in self
            .model
            .store
            .config
            .macros
            .iter()
            .enumerate()
            .filter(|(_, m)| m.name.to_lowercase().contains(&search))
        {
            count += 1;
            entries = entries.child(
                Button::new(SharedString::from(format!("macro-library-{index}")))
                    .ghost()
                    .w_full()
                    .h(px(48.))
                    .px(px(12.))
                    .flex_shrink_0()
                    .rounded(px(12.))
                    .bg(recessed_fill())
                    .border_1()
                    .border_color(rgba(BORDER))
                    .when(self.model.macro_index == index, |b| {
                        b.bg(selected_fill()).border_color(rgb(LAVENDER_DEEP))
                    })
                    .accessibility_label(format!("Select macro {}", m.name))
                    .child(
                        row()
                            .w_full()
                            .gap(px(8.))
                            .child(icon("mouse", 15.).text_color(rgb(
                                if self.model.macro_index == index {
                                    LAVENDER
                                } else {
                                    FROST
                                },
                            )))
                            .child(text(m.name.clone()).flex_1().min_w_0().text_size(px(12.)))
                            .child(
                                mono(m.actions.len().to_string())
                                    .text_size(px(10.))
                                    .text_color(rgb(MUTED)),
                            ),
                    )
                    .on_click(cx.listener(move |s, _, w, cx| s.select_macro(index, w, cx))),
            );
        }
        if count == 0 {
            entries = entries.child(div().p(px(12.)).child(caption(if search.is_empty() {
                "Create your first macro to begin."
            } else {
                "No matching macros."
            })));
        }
        panel()
            .w(px(if compact { 210. } else { 248. }))
            .h_full()
            .p(px(16.))
            .gap(px(14.))
            .flex_shrink_0()
            .child(
                row()
                    .gap(px(6.))
                    .child(
                        text(format!(
                            "Macro Library ({})",
                            self.model.store.config.macros.len()
                        ))
                        .text_size(px(14.))
                        .font_weight(FontWeight::SEMIBOLD),
                    )
                    .child(
                        tool("new-macro", "plus", "New macro")
                            .bg(selected_fill())
                            .border_1()
                            .border_color(rgb(LAVENDER_DEEP))
                            .disabled(self.recording.is_some())
                            .on_click(cx.listener(|s, _, w, cx| s.new_macro(false, w, cx))),
                    ),
            )
            .child(
                Input::new(&self.macro_search)
                    .prefix(icon("search", 15.))
                    .aria_label("Search macros"),
            )
            .child(entries)
    }

    fn macro_insert_menu(&self, cx: &Context<Self>) -> AnyElement {
        let weak = cx.entity().downgrade();
        tool("macro-insert", "list-plus", "Insert action")
            .disabled(self.recording.is_some())
            .child(text("Insert").text_size(px(11.)))
            .child(icon("chevron-down", 12.))
            .dropdown_menu(move |mut menu, _, _| {
                for (label, release, after) in [
                    ("Key down · after selection", false, true),
                    ("Key up · after selection", true, true),
                    ("Key down · before selection", false, false),
                    ("Key up · before selection", true, false),
                ] {
                    let weak = weak.clone();
                    menu = menu.item(PopupMenuItem::new(label).on_click(move |_, _, cx| {
                        let _ = weak.update(cx, |s, cx| s.insert_macro_action(release, after, cx));
                    }));
                }
                menu
            })
            .into_any_element()
    }

    fn macro_actions_menu(&self, cx: &Context<Self>) -> AnyElement {
        let weak = cx.entity().downgrade();
        tool("macro-options", "ellipsis", "Macro options")
            .disabled(self.recording.is_some())
            .dropdown_menu(move |menu, _, _| {
                let rename = weak.clone();
                let duplicate = weak.clone();
                let delete = weak.clone();
                menu.item(PopupMenuItem::new("Rename").on_click(move |_, _, cx| {
                    let _ = rename.update(cx, |s, cx| {
                        s.macro_editor.rename = !s.macro_editor.rename;
                        cx.notify();
                    });
                }))
                .item(PopupMenuItem::new("Duplicate").on_click(move |_, w, cx| {
                    let _ = duplicate.update(cx, |s, cx| s.new_macro(true, w, cx));
                }))
                .item(
                    PopupMenuItem::new("Delete locally…").on_click(move |_, _, cx| {
                        let _ = delete.update(cx, |s, cx| {
                            s.macro_editor.confirm_delete = true;
                            cx.notify();
                        });
                    }),
                )
            })
            .into_any_element()
    }

    fn macro_binding_menu(&self, cx: &Context<Self>) -> AnyElement {
        let weak = cx.entity().downgrade();
        tool("macro-bind", "link2", "Assign macro to a mouse button")
            .disabled(self.recording.is_some())
            .child(text("Assign to button").text_size(px(11.)))
            .dropdown_menu(move |mut menu, _, _| {
                for (slot, name) in [
                    (0, "Left Click"),
                    (1, "Right Click"),
                    (2, "Middle Click"),
                    (6, "Forward"),
                    (7, "Back"),
                ] {
                    let weak = weak.clone();
                    menu = menu.item(PopupMenuItem::new(name).on_click(move |_, w, cx| {
                        let _ = weak.update(cx, |s, cx| {
                            s.bind_macro(slot, w, cx);
                        });
                    }));
                }
                menu
            })
            .into_any_element()
    }

    fn macro_key_menu(&self, row: usize, key: u8, cx: &Context<Self>) -> AnyElement {
        let weak = cx.entity().downgrade();
        Button::new(SharedString::from(format!("macro-key-{row}")))
            .ghost()
            .h(px(30.))
            .w_full()
            .px(px(8.))
            .rounded(px(7.))
            .accessibility_label(format!("Key for action {}: {}", row + 1, key_name(key)))
            .child(
                crate::ui::controls::row()
                    .w_full()
                    .gap(px(5.))
                    .child(text(key_name(key)).text_size(px(12.)))
                    .child(icon("chevron-down", 12.)),
            )
            .dropdown_menu(move |mut menu, _, _| {
                for key in (0xF1..=0xF5).chain(4..=82).chain(0xE0..=0xE7) {
                    let weak = weak.clone();
                    menu =
                        menu.item(PopupMenuItem::new(key_name(key)).on_click(move |_, w, cx| {
                            let _ = weak.update(cx, |s, cx| {
                                let mut macros = s.model.store.config.macros.clone();
                                if let Some(a) = macros
                                    .get_mut(s.model.macro_index)
                                    .and_then(|m| m.actions.get_mut(row))
                                {
                                    a.key = key;
                                    if s.commit_macros(macros, s.model.macro_index, cx) {
                                        s.select_macro_row(row, w, cx);
                                    }
                                }
                            });
                        }));
                }
                menu
            })
            .into_any_element()
    }

    fn macro_event_menu(&self, row: usize, release: bool, cx: &Context<Self>) -> AnyElement {
        let weak = cx.entity().downgrade();
        Button::new(SharedString::from(format!("macro-event-{row}")))
            .ghost()
            .h(px(30.))
            .w_full()
            .px(px(8.))
            .accessibility_label(format!("Event for action {}", row + 1))
            .child(
                div()
                    .w_full()
                    .flex()
                    .items_center()
                    .gap(px(6.))
                    .child(icon(
                        if release {
                            "arrow-up-from-line"
                        } else {
                            "arrow-down-to-line"
                        },
                        14.,
                    ))
                    .child(text(if release { "Key Up" } else { "Key Down" }).text_size(px(12.))),
            )
            .dropdown_menu(move |mut menu, _, _| {
                for (release, label) in [(false, "Key Down"), (true, "Key Up")] {
                    let weak = weak.clone();
                    menu = menu.item(PopupMenuItem::new(label).on_click(move |_, _, cx| {
                        let _ = weak.update(cx, |s, cx| {
                            let mut macros = s.model.store.config.macros.clone();
                            if let Some(a) = macros
                                .get_mut(s.model.macro_index)
                                .and_then(|m| m.actions.get_mut(row))
                            {
                                a.release = release;
                                s.commit_macros(macros, s.model.macro_index, cx);
                            }
                        });
                    }));
                }
                menu
            })
            .into_any_element()
    }

    pub(in crate::ui) fn macro_controls(
        &self,
        cx: &Context<Self>,
        compact: bool,
        height: f32,
    ) -> Div {
        let mut view = panel()
            .h_full()
            .flex_1()
            .min_w_0()
            .p(px(if compact { 16. } else { 20. }))
            .gap(px(12.));
        if let Some(m) = self.model.store.config.macros.get(self.model.macro_index) {
            let recording = self.recording.is_some();
            let actions = self
                .recording
                .as_ref()
                .filter(|r| r.macro_id == m.id)
                .map(|r| r.actions.as_slice())
                .unwrap_or(&m.actions);
            let bytes: usize = if recording {
                actions
                    .iter()
                    .map(|a| if a.delay <= 1270 { 2 } else { 4 })
                    .sum()
            } else {
                encoded_bytes(m)
            };
            let duration: u64 = actions.iter().map(|a| u64::from(a.delay)).sum();
            view = view.child(
                row()
                    .gap(px(8.))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .flex()
                            .items_center()
                            .gap(px(8.))
                            .child(icon("zap", 20.).text_color(rgb(LAVENDER)))
                            .child(
                                text(m.name.clone())
                                    .text_size(px(17.))
                                    .font_weight(FontWeight::SEMIBOLD),
                            )
                            .child(
                                tool("macro-rename", "pencil", "Rename macro")
                                    .disabled(recording)
                                    .on_click(cx.listener(|s, _, _, cx| {
                                        s.macro_editor.rename = !s.macro_editor.rename;
                                        cx.notify();
                                    })),
                            ),
                    )
                    .child(
                        mono(format!(
                            "{} actions · {:.2} s",
                            actions.len(),
                            duration as f64 / 1000.
                        ))
                        .text_size(px(10.))
                        .text_color(rgb(MUTED)),
                    )
                    .child(self.macro_actions_menu(cx)),
            );
            if self.macro_editor.rename {
                view = view.child(
                    Input::new(&self.macro_fields[1])
                        .disabled(recording)
                        .aria_label("Macro name · maximum 20 UTF-8 bytes"),
                );
            }
            let sync = if !self.model.valid {
                "Check input"
            } else if self.model.write_unconfirmed() {
                "Sync unconfirmed"
            } else if self.model.status.connected.is_none() {
                "Saved locally"
            } else if self.model.dirty_at.is_some() || self.model.in_flight.is_some() {
                "Syncing…"
            } else {
                "Automatic sync"
            };
            view = view.child(
                row()
                    .gap(px(6.))
                    .pb(px(10.))
                    .border_b_1()
                    .border_color(rgba(BORDER))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(5.))
                            .child(
                                tool(
                                    "macro-record-toggle",
                                    "circle",
                                    if recording {
                                        "Stop recording"
                                    } else {
                                        "Record keys"
                                    },
                                )
                                .when(recording, |b| {
                                    b.bg(selected_fill())
                                        .border_1()
                                        .border_color(rgb(LAVENDER_DEEP))
                                })
                                .child(
                                    text(if recording { "Recording" } else { "Record" })
                                        .text_size(px(11.)),
                                )
                                .on_click(cx.listener(
                                    |s, _, w, cx| {
                                        s.macro_editor.row = None;
                                        s.set_editor_error(102, None);
                                        s.toggle_recording(w, cx);
                                    },
                                )),
                            )
                            .child(
                                tool("macro-stop", "square", "Stop recording")
                                    .disabled(!recording)
                                    .on_click(cx.listener(|s, _, w, cx| s.toggle_recording(w, cx))),
                            )
                            .child(self.macro_insert_menu(cx))
                            .child(
                                tool("macro-undo", "undo2", "Undo macro edit")
                                    .disabled(
                                        recording
                                            || !self
                                                .macro_editor
                                                .can_undo(&self.model.store.config.macros),
                                    )
                                    .on_click(
                                        cx.listener(|s, _, w, cx| s.macro_history(false, w, cx)),
                                    ),
                            )
                            .child(
                                tool("macro-redo", "redo2", "Redo macro edit")
                                    .disabled(
                                        recording
                                            || !self
                                                .macro_editor
                                                .can_redo(&self.model.store.config.macros),
                                    )
                                    .on_click(
                                        cx.listener(|s, _, w, cx| s.macro_history(true, w, cx)),
                                    ),
                            ),
                    )
                    .child(caption(sync).text_size(px(10.))),
            );
            if recording {
                view = view.child(
                    caption("Recording focused keys · Stop to keep this sequence")
                        .text_color(rgb(LAVENDER)),
                );
            }
            if self.macro_editor.confirm_delete {
                view=view.child(div().flex().flex_col().gap(px(6.)).p(px(10.)).rounded(px(10.)).bg(recessed_fill())
                    .child(caption("Remove this local definition? Onboard data and button bindings remain."))
                    .child(row().child(Button::new("macro-delete-confirm").label("Delete locally").on_click(cx.listener(|s,_,w,cx|s.delete_local_macro(w,cx))))
                        .child(Button::new("macro-delete-cancel").ghost().label("Cancel").on_click(cx.listener(|s,_,_,cx|{s.macro_editor.confirm_delete=false;cx.notify();})))));
            }
            let columns =
                |number: AnyElement, event: AnyElement, key: AnyElement, delay: AnyElement| {
                    div()
                        .flex()
                        .items_center()
                        .gap(px(8.))
                        .px(px(10.))
                        .child(div().w(px(24.)).child(number))
                        .child(div().flex_1().min_w_0().child(event))
                        .child(div().flex_1().min_w_0().child(key))
                        .child(div().w(px(if compact { 84. } else { 100. })).child(delay))
                };
            let mut body = div()
                .id("macro-action-table")
                .flex_1()
                .min_h_0()
                .overflow_y_scrollbar()
                .flex()
                .flex_col();
            if actions.is_empty() {
                body = body.child(
                    div()
                        .flex_1()
                        .flex()
                        .flex_col()
                        .items_center()
                        .justify_center()
                        .gap(px(10.))
                        .p(px(20.))
                        .child(icon("list-plus", 28.).text_color(rgb(MUTED)))
                        .child(text("Build your sequence").font_weight(FontWeight::MEDIUM))
                        .child(caption("Record keys or insert a press/release action.")),
                );
            }
            for (index, a) in actions.iter().enumerate() {
                let selected = self.macro_editor.row == Some(index) && !recording;
                let event = if selected {
                    self.macro_event_menu(index, a.release, cx)
                } else {
                    Button::new(SharedString::from(format!("macro-select-row-{index}")))
                        .ghost()
                        .w_full()
                        .h(px(34.))
                        .px(px(8.))
                        .accessibility_label(format!("Select action {}", index + 1))
                        .child(
                            div()
                                .w_full()
                                .flex()
                                .items_center()
                                .gap(px(6.))
                                .child(icon(
                                    if a.release {
                                        "arrow-up-from-line"
                                    } else {
                                        "arrow-down-to-line"
                                    },
                                    14.,
                                ))
                                .child(
                                    text(if a.release { "Key Up" } else { "Key Down" })
                                        .text_size(px(12.)),
                                ),
                        )
                        .disabled(recording)
                        .on_click(cx.listener(move |s, _, w, cx| s.select_macro_row(index, w, cx)))
                        .into_any_element()
                };
                let key = if selected {
                    self.macro_key_menu(index, a.key, cx)
                } else {
                    text(key_name(a.key)).text_size(px(12.)).into_any_element()
                };
                let delay = if selected {
                    Input::new(&self.macro_fields[4])
                        .aria_label(format!("Delay for action {} in milliseconds", index + 1))
                        .into_any_element()
                } else {
                    mono(format!("{} ms", a.delay))
                        .text_size(px(11.))
                        .text_color(rgb(FROST))
                        .into_any_element()
                };
                body = body.child(
                    columns(
                        mono((index + 1).to_string())
                            .text_size(px(10.))
                            .text_color(rgb(MUTED))
                            .into_any_element(),
                        event,
                        key,
                        delay,
                    )
                    .h(px(40.))
                    .flex_shrink_0()
                    .border_b_1()
                    .border_color(rgba(0xE0E4EB0A))
                    .when(selected, |d| d.bg(selected_fill())),
                );
            }
            let table = div()
                .flex_1()
                .min_h(px(100.))
                .flex()
                .flex_col()
                .rounded(px(12.))
                .bg(recessed_fill())
                .border_1()
                .border_color(rgba(0xE0E4EB12))
                .overflow_hidden()
                .child(
                    columns(
                        caption("#").into_any_element(),
                        caption("Action").into_any_element(),
                        caption("Key / Button").into_any_element(),
                        caption("Delay").into_any_element(),
                    )
                    .h(px(30.))
                    .flex_shrink_0()
                    .bg(rgba(0x10131970)),
                )
                .child(body);
            view = view.child(if self.macro_editor.advanced {
                self.macro_advanced(cx)
            } else {
                table.into_any_element()
            });
            if let Some(row_index) = self
                .macro_editor
                .row
                .filter(|row| *row < m.actions.len() && !self.macro_editor.advanced)
            {
                view = view.child(
                    row()
                        .gap(px(6.))
                        .child(caption(&format!("Action {}", row_index + 1)))
                        .child(
                            div().flex().gap(px(4.)).children(
                                [
                                    (
                                        "macro-row-up",
                                        "arrow-up",
                                        "Move action up",
                                        "up",
                                        row_index == 0,
                                    ),
                                    (
                                        "macro-row-down",
                                        "arrow-down",
                                        "Move action down",
                                        "down",
                                        row_index + 1 == m.actions.len(),
                                    ),
                                    ("macro-row-copy", "copy", "Duplicate action", "copy", false),
                                    (
                                        "macro-row-delete",
                                        "trash2",
                                        "Delete action",
                                        "delete",
                                        false,
                                    ),
                                    ("macro-clear", "list-plus", "Clear sequence", "clear", false),
                                ]
                                .into_iter()
                                .map(
                                    |(id, symbol, label, op, disabled)| {
                                        tool(id, symbol, label)
                                            .disabled(recording || disabled)
                                            .on_click(cx.listener(move |s, _, w, cx| {
                                                s.mutate_macro_action(op, w, cx)
                                            }))
                                    },
                                ),
                            ),
                        ),
                );
            }
            let mode = m.mode.min(2) as usize;
            view = view.child(
                div()
                    .pt(px(10.))
                    .border_t_1()
                    .border_color(rgba(BORDER))
                    .flex()
                    .gap(px(12.))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .flex()
                            .flex_col()
                            .gap(px(6.))
                            .child(caption("Playback mode"))
                            .child(
                                self.dropdown(
                                    "macro-mode",
                                    ["Fixed loop", "Until key press", "While held"][mode].into(),
                                    ["Fixed loop", "Until key press", "While held"]
                                        .iter()
                                        .map(|s| s.to_string())
                                        .collect(),
                                    cx,
                                    |s, i, _, cx| {
                                        if s.recording.is_none() {
                                            let mut macros = s.model.store.config.macros.clone();
                                            macros[s.model.macro_index].mode = i as u8;
                                            s.commit_macros(macros, s.model.macro_index, cx);
                                        }
                                    },
                                ),
                            ),
                    )
                    .child(
                        div()
                            .w(px(if compact { 90. } else { 120. }))
                            .flex()
                            .flex_col()
                            .gap(px(6.))
                            .child(caption("Loop count"))
                            .child(
                                Input::new(&self.macro_fields[2])
                                    .disabled(recording || m.mode != 0)
                                    .aria_label("Loop count · 1–255"),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(6.))
                            .child(caption("Capacity"))
                            .child(
                                well().child(
                                    mono(format!("{bytes} / 100 B"))
                                        .text_size(px(11.))
                                        .text_color(rgb(if bytes >= 90 { CAUTION } else { FROST })),
                                ),
                            ),
                    ),
            );
            view = view.child(
                row().gap(px(6.)).child(self.macro_binding_menu(cx)).child(
                    tool(
                        "macro-advanced",
                        "sliders-horizontal",
                        "Advanced macro options",
                    )
                    .on_click(cx.listener(|s, _, _, cx| {
                        s.macro_editor.advanced = !s.macro_editor.advanced;
                        cx.notify();
                    })),
                ),
            );
            if let Some(error) = self
                .field_errors
                .get(&100)
                .or(self.field_errors.get(&102))
                .or(self.macro_editor.error.as_ref())
            {
                view = view.child(
                    text(error.clone())
                        .text_size(px(11.))
                        .text_color(rgb(DANGER)),
                );
            }
        } else {
            view = view.child(
                div()
                    .flex_1()
                    .flex()
                    .flex_col()
                    .items_center()
                    .justify_center()
                    .gap(px(12.))
                    .child(icon("zap", 32.).text_color(rgb(LAVENDER)))
                    .child(text("Your next sequence starts here").text_size(px(18.)))
                    .child(caption(
                        "Create a macro or read an onboard definition by ID.",
                    ))
                    .child(
                        Button::new("macro-empty-new")
                            .primary()
                            .label("New macro")
                            .on_click(cx.listener(|s, _, w, cx| s.new_macro(false, w, cx))),
                    )
                    .child(self.macro_read_controls(cx))
                    .children(
                        self.macro_editor
                            .error
                            .as_ref()
                            .map(|e| text(e.clone()).text_size(px(11.)).text_color(rgb(DANGER))),
                    ),
            );
        }
        div()
            .h(px((height - 196.).max(400.)))
            .flex()
            .gap(px(16.))
            .min_w_0()
            .child(self.macro_library(compact, cx))
            .child(
                view.id("macro-recording-pad")
                    .track_focus(&self.recording_focus)
                    .on_key_down(cx.listener(|s, event: &KeyDownEvent, _, cx| {
                        if s.recording.is_some() && !event.is_held {
                            s.record_stroke(&event.keystroke, false, cx);
                        }
                    }))
                    .on_key_up(cx.listener(|s, event: &KeyUpEvent, _, cx| {
                        if s.recording.is_some() {
                            s.record_stroke(&event.keystroke, true, cx);
                        }
                    })),
            )
    }

    fn macro_read_controls(&self, cx: &Context<Self>) -> Div {
        div()
            .flex()
            .flex_col()
            .gap(px(8.))
            .child(caption("Read onboard macro · ID 0–255"))
            .child(Input::new(&self.macro_read_id).aria_label("Macro ID to read without writing"))
            .child(
                Button::new("read-macro")
                    .ghost()
                    .child(icon("download", 15.))
                    .label("Read from mouse")
                    .on_click(cx.listener(|s, _, _, cx| {
                        match s.macro_read_id.read(cx).value().parse::<u8>() {
                            Ok(id) => {
                                s.recording = None;
                                s.model.request_macro(id);
                            }
                            Err(_) => s.macro_editor.error = Some("Macro ID must be 0–255".into()),
                        }
                        cx.notify();
                    })),
            )
    }

    fn macro_advanced(&self, cx: &Context<Self>) -> AnyElement {
        div().id("macro-advanced-panel").flex_1().min_h_0().overflow_y_scrollbar().flex().flex_col().gap(px(12.)).p(px(16.)).rounded(px(10.)).bg(recessed_fill())
            .child(text("Advanced macro options").font_weight(FontWeight::SEMIBOLD))
            .child(caption(if self.macro_editor.row.is_some() {"Raw HID code edits the selected action."} else {"Raw HID code supplies the next inserted action."}))
            .child(row().items_start()
                .child(div().flex_1().min_w_0().flex().flex_col().gap(px(5.)).child(caption("Macro ID · 0–255")).child(Input::new(&self.macro_fields[0]).disabled(self.recording.is_some()).aria_label("Macro ID · 0–255")))
                .child(div().flex_1().min_w_0().flex().flex_col().gap(px(5.)).child(caption("Raw HID code · 00–FF")).child(Input::new(&self.macro_fields[3]).disabled(self.recording.is_some()).aria_label("Key code · hex"))))
            .child(ColorPicker::new(&self.macro_picker).label("Indicator color").accessibility_label("Macro indicator color"))
            .child(caption("Delays: 10–50,000 ms, step 10. Names: 20 UTF-8 bytes. ID edits do not rebind existing buttons."))
            .child(row().child(Input::new(&self.macro_read_id).aria_label("Macro ID to read without writing"))
                .child(Button::new("read-macro").ghost().child(icon("download",15.)).label("Read macro ID").on_click(cx.listener(|s,_,_,cx|{
                    match s.macro_read_id.read(cx).value().parse::<u8>() {
                        Ok(id)=>{s.recording=None;s.model.request_macro(id);}
                        Err(_)=>s.macro_editor.error=Some("Macro ID must be 0–255".into()),
                    }cx.notify();
                })))).into_any_element()
    }
}
