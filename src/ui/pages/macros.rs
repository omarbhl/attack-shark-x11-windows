//! Macro studio: persistent library, editable sequence and supported onboard playback.
use crate::ui::controls::icon;
use crate::ui::macro_editor::key_name;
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
const TYPES: [(&str, &str, &str); 4] = [
    ("play", "No repeat", "Run once or set a count"),
    ("repeat", "Repeat while held", "Stop when you release"),
    ("zap", "Toggle", "Press again to stop"),
    ("layers", "Sequence", "Press, hold and release"),
];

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
                            .child(
                                div()
                                    .size(px(11.))
                                    .rounded_full()
                                    .border_1()
                                    .border_color(rgba(BORDER))
                                    .bg(rgb(u32::from_be_bytes([0, m.rgb[0], m.rgb[1], m.rgb[2]]))),
                            )
                            .child(text(m.name.clone()).flex_1().min_w_0().text_size(px(12.)))
                            .child(caption(if m.sequence.is_some() {
                                "Sequence"
                            } else {
                                TYPES[[0, 2, 1][m.mode.min(2) as usize]].1
                            }))
                            .child(
                                mono(format!("{} steps", m.events().count()))
                                    .text_size(px(10.))
                                    .text_color(rgb(MUTED)),
                            ),
                    )
                    .on_click(cx.listener(move |s, _, w, cx| {
                        s.macro_search.update(cx, |f, cx| f.set_value("", w, cx));
                        s.select_macro(index, w, cx)
                    })),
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
                            .child(text("New macro"))
                            .bg(selected_fill())
                            .border_1()
                            .border_color(rgb(LAVENDER_DEEP))
                            .disabled(self.recording.is_some())
                            .on_click(cx.listener(|s, _, w, cx| {
                                s.macro_editor.library = false;
                                s.macro_editor.picking = true;
                                s.macro_search.update(cx, |f, cx| f.set_value("", w, cx));
                                cx.notify();
                            })),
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
        tool("macro-insert", "plus", "Add step")
            .h(px(42.))
            .bg(selected_fill())
            .disabled(self.recording.is_some())
            .child(icon("chevron-down", 12.))
            .dropdown_menu(move |mut menu, _, _| {
                for (name, key) in [
                    ("Left click", 0xf1),
                    ("Right click", 0xf2),
                    ("Middle click", 0xf3),
                    ("Key pair · A", 4),
                ] {
                    let weak = weak.clone();
                    menu = menu.item(PopupMenuItem::new(name).on_click(move |_, w, cx| {
                        let _ = weak.update(cx, |s, cx| s.append_pair(key, w, cx));
                    }));
                }
                menu = menu.separator();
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
        let config = &self.model.store.config;
        let Some(m) = config.macros.get(self.model.macro_index) else {
            return div().into_any_element();
        };
        let id = m.id;
        let onboard = m.onboard_compatible();
        let buttons = config.buttons;
        let ready = m.complete()
            && m.events()
                .all(|a| crate::device::playback::supported(a.key));
        let assigned = buttons
            .iter()
            .position(|&b| b == [19, 255, id] || b == [18, 0, id]);
        let slots = [
            (0, "Left Click"),
            (1, "Right Click"),
            (2, "Middle Click"),
            (6, "Forward"),
            (7, "Back"),
        ];
        let title = slots
            .iter()
            .find(|(n, _)| Some(*n) == assigned)
            .map(|(_, name)| format!("Assigned · {name}"))
            .unwrap_or("Assign to button".into());
        tool("macro-bind", "link2", "Assign macro to a mouse button")
            .disabled(self.recording.is_some() || !m.complete())
            .child(text(title).text_size(px(11.)))
            .dropdown_menu(move |mut menu, w, cx| {
                menu = menu.label("Windows · app or tray required");
                for (slot, name) in slots {
                    let weak = weak.clone();
                    let protect = slot == 0 && !buttons[1..].iter().any(|b| b[0] == 2);
                    menu = menu.item(
                        PopupMenuItem::new(name)
                            .checked(buttons[slot] == [19, 255, id])
                            .disabled(!ready || protect)
                            .on_click(move |_, w, cx| {
                                let _ = weak.update(cx, |s, cx| {
                                    if s.model
                                        .store
                                        .config
                                        .macros
                                        .get(s.model.macro_index)
                                        .is_some_and(|m| m.id == id)
                                    {
                                        s.bind_macro(slot, w, cx);
                                    }
                                });
                            }),
                    );
                }
                let weak = weak.clone();
                if !onboard {
                    return menu;
                }
                menu.separator().submenu(
                    "Onboard upload · experimental",
                    w,
                    cx,
                    move |mut sub, _, _| {
                        for (slot, name) in slots {
                            let weak = weak.clone();
                            sub = sub.item(
                                PopupMenuItem::new(name)
                                    .checked(buttons[slot] == [18, 0, id])
                                    .disabled(slot == 0 && !buttons[1..].iter().any(|b| b[0] == 2))
                                    .on_click(move |_, w, cx| {
                                        let _ = weak.update(cx, |s, cx| {
                                            if let Some(i) = s
                                                .model
                                                .store
                                                .config
                                                .macros
                                                .iter()
                                                .position(|m| m.id == id)
                                            {
                                                s.assign_macro(slot, i, true, w, cx);
                                            }
                                        });
                                    }),
                            );
                        }
                        sub
                    },
                )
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
            .dropdown_menu(move |mut menu, w, cx| {
                for (group, range) in [
                    ("Mouse", 0xf1..=0xf5),
                    ("Letters", 4..=29),
                    ("Numbers", 30..=39),
                    ("Editing & symbols", 40..=57),
                    ("Function keys", 58..=69),
                    ("Navigation", 70..=82),
                    ("Modifiers", 0xe0..=0xe7),
                ] {
                    let weak = weak.clone();
                    menu = menu.submenu(group, w, cx, move |mut menu, _, _| {
                        for key in range.clone() {
                            let weak = weak.clone();
                            menu = menu.item(PopupMenuItem::new(key_name(key)).on_click(
                                move |_, w, cx| {
                                    let _ = weak.update(cx, |s, cx| {
                                        let mut macros = s.model.store.config.macros.clone();
                                        if let Some(m) = macros.get_mut(s.model.macro_index) {
                                            let actions = m.phase_mut(s.macro_editor.phase);
                                            let Some(a) = actions.get(row) else { return };
                                            let start = row.saturating_sub(usize::from(a.release));
                                            if actions.get(start..start + 2).is_some_and(|pair| {
                                                !pair[0].release
                                                    && pair[1].release
                                                    && pair[0].key == pair[1].key
                                            }) {
                                                actions[start].key = key;
                                                actions[start + 1].key = key;
                                            } else {
                                                actions[row].key = key;
                                            }
                                            if s.commit_macros(macros, s.model.macro_index, cx) {
                                                s.select_macro_row(row, w, cx);
                                            }
                                        }
                                    });
                                },
                            ));
                        }
                        menu.max_h(px(280.)).scrollable(true)
                    });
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
                                .and_then(|m| m.phase_mut(s.macro_editor.phase).get_mut(row))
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

    fn type_picker(&self, cx: &Context<Self>) -> Div {
        let mut cards = div().w_full().flex().gap(px(12.));
        for (i, (symbol, title, detail)) in TYPES.iter().copied().enumerate() {
            cards = cards.child(
                Button::new(SharedString::from(format!("macro-type-{i}")))
                    .ghost()
                    .flex_1()
                    .min_w_0()
                    .h(px(154.))
                    .rounded(px(16.))
                    .bg(recessed_fill())
                    .border_1()
                    .border_color(rgba(BORDER))
                    .accessibility_label(title)
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(12.))
                            .items_center()
                            .child(icon(symbol, 30.).text_color(rgb(LAVENDER)))
                            .child(text(title).font_weight(FontWeight::SEMIBOLD))
                            .child(caption(detail).text_size(px(10.))),
                    )
                    .on_click(cx.listener(move |s, _, w, cx| s.choose_kind(i, w, cx))),
            );
        }
        div()
            .flex_1()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap(px(20.))
            .child(
                text("Choose how your macro runs")
                    .text_size(px(21.))
                    .font_weight(FontWeight::SEMIBOLD),
            )
            .child(cards)
            .child(caption("You can change the playback type in the editor."))
    }

    fn timeline(
        &self,
        actions: &[crate::protocol::MacroAction],
        delay: Option<u16>,
        cx: &Context<Self>,
    ) -> AnyElement {
        let recording = self.recording.is_some();
        let mut tiles = div()
            .w_full()
            .flex()
            .flex_wrap()
            .items_center()
            .gap_y(px(14.))
            .gap_x(px(4.));
        for (i, a) in actions.iter().enumerate() {
            let selected = !recording && self.macro_editor.row == Some(i);
            let name = key_name(a.key);
            let direction = if a.release { "Up" } else { "Down" };
            let mut chip = div()
                .flex()
                .items_center()
                .justify_center()
                .gap(px(5.))
                .px(px(10.))
                .min_w(px(42.))
                .h(px(38.))
                .rounded(px(10.))
                .border_1()
                .bg(if selected {
                    selected_fill()
                } else {
                    glass_fill()
                })
                .border_color(rgba(if selected { 0xb9a5f5ee } else { BORDER }));
            if a.key >= 0xf1 {
                chip = chip.child(icon("mouse", 16.));
            }
            chip = chip.child(
                text(name.clone())
                    .text_size(px(12.))
                    .font_weight(FontWeight::MEDIUM),
            );
            let arrow = |visible: bool| {
                div()
                    .h(px(15.))
                    .when(visible && !self.macro_editor.hide_direction, |d| {
                        d.child(
                            icon(if a.release { "arrow-up" } else { "arrow-down" }, 13.)
                                .text_color(rgb(LAVENDER)),
                        )
                    })
            };
            tiles = tiles.child(
                Button::new(SharedString::from(format!("macro-select-row-{i}")))
                    .ghost()
                    .h(px(74.))
                    .px(px(2.))
                    .disabled(recording)
                    .accessibility_label(format!("{} {name} {direction}", i + 1))
                    .tooltip(format!("{name} · {direction}"))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .items_center()
                            .child(arrow(a.release))
                            .child(chip)
                            .child(arrow(!a.release)),
                    )
                    .on_click(cx.listener(move |s, _, w, cx| s.select_macro_row(i, w, cx))),
            );
            if delay.is_none() {
                tiles = tiles.child(
                    Button::new(("macro-delay", i))
                        .ghost()
                        .h(px(48.))
                        .px(px(4.))
                        .disabled(recording)
                        .accessibility_label(format!("Edit delay after action {}", i + 1))
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .items_center()
                                .gap(px(2.))
                                .child(mono(a.delay.to_string()).text_size(px(12.)))
                                .child(div().h(px(1.)).w(px(30.)).bg(rgba(BORDER_HIGHLIGHT)))
                                .child(caption("ms").text_size(px(10.))),
                        )
                        .on_click(cx.listener(move |s, _, w, cx| s.select_macro_row(i, w, cx))),
                );
            }
        }
        tiles = tiles.child(self.macro_insert_menu(cx));
        let mut area = div()
            .id("macro-action-table")
            .min_h_0()
            .flex_1()
            .overflow_y_scrollbar()
            .bg(recessed_fill())
            .rounded(px(14.))
            .p(px(16.));
        if actions.is_empty() {
            area = area.child(div().mb(px(10.)).child(caption(if recording {
                "Press keys now. Stop to keep the recording."
            } else {
                "Record keys or add a click. Select any step to edit it."
            })));
        }
        area.child(tiles).into_any_element()
    }

    pub(in crate::ui) fn macro_controls(
        &self,
        cx: &Context<Self>,
        compact: bool,
        height: f32,
    ) -> Div {
        let recording = self.recording.is_some();
        let ed = &self.macro_editor;
        let library = &self.model.store.config.macros;
        let selected = library.get(self.model.macro_index);
        let show_library = ed.library || !self.macro_search.read(cx).value().is_empty();
        let root = div()
            .h(px((height - 260.).max(370.)))
            .flex()
            .gap(px(12.))
            .min_w_0();
        if show_library {
            return root
                .child(self.macro_library(compact, cx).flex_1())
                .child(panel().w(px(240.)).child(self.macro_read_controls(cx)));
        }
        let mut view = panel()
            .flex_1()
            .min_w_0()
            .h_full()
            .p(px(if compact { 13. } else { 18. }))
            .gap(px(if compact { 8. } else { 12. }));
        let library_btn = tool("macro-library-open", "layers", "Macro library")
            .disabled(recording)
            .child(text("Library"))
            .on_click(cx.listener(|s, _, _, cx| {
                s.macro_editor.library = true;
                cx.notify();
            }));
        if ed.picking || selected.is_none() {
            return root.child(
                view.id("macro-type-picker")
                    .child(
                        row()
                            .child(library_btn)
                            .child(text("New macro").font_weight(FontWeight::SEMIBOLD))
                            .child(
                                tool("macro-close-picker", "close", "Return to library").on_click(
                                    cx.listener(|s, _, _, cx| {
                                        s.macro_editor.picking = false;
                                        s.macro_editor.library = true;
                                        cx.notify();
                                    }),
                                ),
                            ),
                    )
                    .child(self.type_picker(cx))
                    .children(ed.error.clone().map(|e| caption(&e))),
            );
        }
        let m = selected.unwrap();
        let actions = self
            .recording
            .as_ref()
            .map(|r| r.actions.as_slice())
            .unwrap_or_else(|| m.phase(ed.phase));
        let kind = if m.sequence.is_some() {
            3
        } else {
            [0, 2, 1][m.mode.min(2) as usize]
        };
        let mut header = row().gap(px(8.)).child(library_btn);
        if ed.rename {
            header = header.child(
                div().flex_1().min_w_0().child(
                    Input::new(&self.macro_fields[1])
                        .aria_label("Macro name")
                        .disabled(recording),
                ),
            );
        } else {
            header = header.child(
                div().flex_1().min_w_0().child(
                    text(m.name.clone())
                        .truncate()
                        .text_size(px(18.))
                        .font_weight(FontWeight::SEMIBOLD),
                ),
            );
        }
        view = view.child(
            header
                .child(
                    tool(
                        "macro-rename",
                        if ed.rename { "check" } else { "pencil" },
                        "Edit name",
                    )
                    .disabled(recording)
                    .on_click(cx.listener(|s, _, _, cx| {
                        s.macro_editor.rename = !s.macro_editor.rename;
                        cx.notify();
                    })),
                )
                .child(
                    tool("new-macro", "plus", "New macro")
                        .disabled(recording)
                        .on_click(cx.listener(|s, _, _, cx| {
                            s.macro_editor.picking = true;
                            cx.notify();
                        })),
                )
                .child(
                    tool("macro-advanced", "sliders-horizontal", "Macro options")
                        .child(text("Options"))
                        .disabled(recording)
                        .when(ed.advanced, |b| b.bg(selected_fill()))
                        .on_click(cx.listener(|s, _, _, cx| {
                            s.macro_editor.advanced = !s.macro_editor.advanced;
                            cx.notify();
                        })),
                )
                .child(self.macro_actions_menu(cx)),
        );
        if ed.confirm_delete {
            view = view.child(
                row()
                    .child(caption("Delete macro and reset its Windows buttons?"))
                    .child(
                        Button::new("macro-delete-confirm")
                            .label("Delete")
                            .on_click(cx.listener(|s, _, w, cx| s.delete_local_macro(w, cx))),
                    )
                    .child(
                        Button::new("macro-delete-cancel")
                            .ghost()
                            .label("Cancel")
                            .on_click(cx.listener(|s, _, _, cx| {
                                s.macro_editor.confirm_delete = false;
                                cx.notify();
                            })),
                    ),
            );
        }
        if ed.advanced {
            view = view.child(self.macro_advanced(cx));
        } else {
            let mut types = row().justify_start().gap(px(5.));
            for (i, (symbol, label, _)) in TYPES.iter().copied().enumerate() {
                types = types.child(
                    Button::new(("macro-kind", i))
                        .ghost()
                        .h(px(34.))
                        .px(px(9.))
                        .rounded(px(9.))
                        .tooltip(label)
                        .accessibility_label(label)
                        .disabled(recording)
                        .when(i == kind, |b| {
                            b.bg(selected_fill())
                                .border_1()
                                .border_color(rgb(LAVENDER_DEEP))
                                .child(text(label).text_size(px(11.)))
                        })
                        .child(icon(symbol, 15.))
                        .on_click(cx.listener(move |s, _, w, cx| s.choose_kind(i, w, cx))),
                );
            }
            if kind == 0 {
                types = types.child(caption("Runs")).child(
                    div().w(px(65.)).child(
                        Input::new(&self.macro_fields[2])
                            .disabled(recording)
                            .aria_label("Run count"),
                    ),
                );
            }
            let mut tools = row().gap(px(3.)).child(
                tool(
                    "macro-record-toggle",
                    if recording { "square" } else { "circle" },
                    if recording {
                        "Stop recording"
                    } else {
                        "Record keyboard"
                    },
                )
                .child(text(if recording { "Stop" } else { "Record" }))
                .when(recording, |b| b.bg(selected_fill()))
                .on_click(cx.listener(|s, _, w, cx| {
                    s.macro_editor.row = None;
                    s.set_editor_error(102, None);
                    s.toggle_recording(w, cx);
                })),
            );
            for (redo, id, symbol, label, enabled) in [
                (false, "macro-undo", "undo2", "Undo", ed.can_undo(library)),
                (true, "macro-redo", "redo2", "Redo", ed.can_redo(library)),
            ] {
                tools = tools.child(
                    tool(id, symbol, label)
                        .disabled(!enabled || recording)
                        .on_click(cx.listener(move |s, _, w, cx| s.macro_history(redo, w, cx))),
                );
            }
            view = view.child(row().child(types).child(tools));
            if m.sequence.is_some() {
                let mut phases = row().justify_start();
                for (i, label) in ["On press", "While held", "On release"]
                    .into_iter()
                    .enumerate()
                {
                    phases = phases.child(
                        Button::new(("macro-phase", i))
                            .ghost()
                            .label(format!("{label}  ·  {}", m.phase(i).len()))
                            .disabled(recording)
                            .when(ed.phase == i, |b| b.bg(selected_fill()))
                            .on_click(cx.listener(move |s, _, _, cx| {
                                s.macro_editor.phase = i;
                                s.macro_editor.row = None;
                                s.set_editor_error(102, None);
                                cx.notify();
                            })),
                    );
                }
                view = view.child(phases);
            }
            view = view.child(self.timeline(actions, m.standard_delay, cx));
            if let Some(i) = ed.row.filter(|i| *i < actions.len() && !recording) {
                let mut controls = row()
                    .justify_start()
                    .gap(px(6.))
                    .child(div().w(px(112.)).child(self.macro_event_menu(
                        i,
                        actions[i].release,
                        cx,
                    )))
                    .child(
                        div()
                            .w(px(136.))
                            .child(self.macro_key_menu(i, actions[i].key, cx)),
                    );
                if m.standard_delay.is_none() {
                    controls = controls
                        .child(div().w(px(80.)).child(
                            Input::new(&self.macro_fields[4]).aria_label("Action delay in ms"),
                        ))
                        .child(caption("ms"));
                }
                for (id, symbol, label, op, disabled) in [
                    ("macro-row-up", "arrow-up", "Move earlier", "up", i == 0),
                    (
                        "macro-row-down",
                        "arrow-down",
                        "Move later",
                        "down",
                        i + 1 == actions.len(),
                    ),
                    ("macro-row-copy", "copy", "Duplicate", "copy", false),
                    ("macro-row-delete", "trash2", "Delete", "delete", false),
                ] {
                    controls = controls.child(tool(id, symbol, label).disabled(disabled).on_click(
                        cx.listener(move |s, _, w, cx| s.mutate_macro_action(op, w, cx)),
                    ));
                }
                view = view.child(controls);
            } else {
                let duration: u64 = actions
                    .iter()
                    .map(|a| u64::from(m.standard_delay.unwrap_or(a.delay)))
                    .sum();
                view = view.child(
                    row()
                        .child(caption(
                            if !m.complete() && !actions.is_empty() && !recording {
                                "Pair each press with a release before assigning."
                            } else {
                                TYPES[kind].2
                            },
                        ))
                        .child(
                            mono(format!("{} steps  ·  {} ms", actions.len(), duration))
                                .text_size(px(11.)),
                        ),
                );
            }
        }
        if let Some(e) = self
            .field_errors
            .get(&100)
            .or(self.field_errors.get(&102))
            .or(ed.error.as_ref())
        {
            view = view.child(text(e.clone()).text_color(rgb(DANGER)).text_size(px(11.)));
        }
        let footer = row()
            .gap(px(8.))
            .child(self.macro_binding_menu(cx))
            .when(
                !recording
                    && m.sequence.is_none()
                    && m.standard_delay.is_none()
                    && m.mode == 2
                    && m.actions.len() == 2
                    && m.actions[0].key == 0xf1
                    && m.complete(),
                |r| {
                    let ms = u32::from(m.actions[0].delay) + u32::from(m.actions[1].delay);
                    r.child(
                        self.dropdown(
                            "macro-cps",
                            format!("{:.1} CPS", 1000. / ms as f32),
                            ["2", "5", "10", "12.5", "16.7", "25", "50"]
                                .map(|c| format!("{c} CPS"))
                                .to_vec(),
                            cx,
                            |s, i, _, cx| {
                                let mut library = s.model.store.config.macros.clone();
                                if let Some(m) = library.get_mut(s.model.macro_index) {
                                    if m.actions.len() != 2
                                        || m.actions[0].key != 0xf1
                                        || m.mode != 2
                                    {
                                        return;
                                    }
                                    let delay = [250, 100, 50, 40, 30, 20, 10][i];
                                    for a in &mut m.actions {
                                        a.delay = delay;
                                    }
                                    s.macro_editor.row = None;
                                    s.set_editor_error(102, None);
                                    s.commit_macros(library, s.model.macro_index, cx);
                                }
                            },
                        ),
                    )
                },
            )
            .child(div().flex_1())
            .child(
                Button::new("macro-reset")
                    .ghost()
                    .label("Reset")
                    .disabled(recording || ed.baseline.is_none())
                    .on_click(cx.listener(|s, _, w, cx| {
                        if let Some(saved) = s.macro_editor.baseline.clone() {
                            s.update_sequence(cx, |m| *m = saved);
                            s.select_macro(s.model.macro_index, w, cx);
                        }
                    })),
            )
            .child(
                Button::new("macro-save")
                    .primary()
                    .label("Save")
                    .disabled(recording || !self.model.valid)
                    .on_click(cx.listener(|s, _, _, cx| {
                        s.model.persist();
                        s.macro_editor.library = true;
                        s.macro_editor.baseline = None;
                        cx.notify();
                    })),
            );
        view = view.child(footer);
        root.child(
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
        let m = &self.model.store.config.macros[self.model.macro_index];
        let delay = m
            .standard_delay
            .map_or("Recorded timing".to_owned(), |ms| format!("{ms} ms"));
        let hide = self.macro_editor.hide_direction;
        div().id("macro-advanced-panel").flex_1().min_h_0().overflow_y_scrollbar().flex().flex_col().gap(px(12.)).p(px(14.)).rounded(px(12.)).bg(recessed_fill())
        .child(row().child(caption("Standard delay")).child(self.dropdown("standard-delay",delay,["Recorded timing","10 ms","25 ms","50 ms","100 ms","200 ms","500 ms","1 second"].map(str::to_owned).to_vec(),cx,|s,i,_,cx|{
            s.update_sequence(cx,|m|m.standard_delay=[None,Some(10),Some(25),Some(50),Some(100),Some(200),Some(500),Some(1000)][i]);
        })).child(Button::new("show-directions").ghost().label(if hide{"Show key up/down"}else{"Hide key up/down"}).on_click(cx.listener(|s,_,_,cx|{s.macro_editor.hide_direction=!s.macro_editor.hide_direction;cx.notify();}))))
        .child(row().child(ColorPicker::new(&self.macro_picker).label("Macro color").accessibility_label("Macro color"))
            .child(caption("Macro ID")).child(div().w(px(72.)).child(Input::new(&self.macro_fields[0]).aria_label("Macro ID")))
            .child(caption("HID key")).child(div().w(px(78.)).child(Input::new(&self.macro_fields[3]).aria_label("Key code · hex"))))
        .child(row().child(caption("Read onboard macro")).child(div().w(px(90.)).child(Input::new(&self.macro_read_id).aria_label("Macro ID to read")))
            .child(Button::new("read-macro").ghost().label("Read from mouse").on_click(cx.listener(|s,_,_,cx|{
                match s.macro_read_id.read(cx).value().parse::<u8>(){Ok(id)=>s.model.request_macro(id),Err(_)=>s.macro_editor.error=Some("Macro ID must be 0–255".into())}
                cx.notify();
            }))))
        .child(caption("Standard timing overrides delays during Windows playback. Choose Recorded timing to restore them."))
        .child(caption("Individual delays use 10 ms steps. Names can use up to 20 UTF-8 bytes."))
        .into_any_element()
    }
}
