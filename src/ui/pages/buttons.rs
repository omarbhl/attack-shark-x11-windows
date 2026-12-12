//! Button mapping: artwork coordinates, selected-button inspector and direct row editing.
use crate::protocol::ACTIONS;
use crate::ui::controls::icon;
use crate::ui::*;

const BUTTONS: &[(usize, &str, &str)] = &[
    (0, "Left Click", "PRIMARY / BUTTON 1"),
    (1, "Right Click", "SECONDARY / BUTTON 2"),
    (2, "Middle Click", "SCROLL WHEEL / BUTTON 3"),
    (6, "Forward", "FRONT SIDE / BUTTON 5"),
    (7, "Back", "REAR SIDE / BUTTON 4"),
];
const SLOTS: &[(usize, &str)] = &[
    (0, "Left Click"),
    (1, "Right Click"),
    (2, "Middle Click"),
    (5, "DPI"),
    (6, "Forward"),
    (7, "Back"),
    (16, "Scroll up"),
    (17, "Scroll down"),
];
const CATEGORIES: &[(&str, &str, &str)] = &[
    ("mouse", "Mouse", "mouse"),
    ("keyboard", "Keyboard", "keyboard"),
    ("media", "Media", "play"),
    ("dpi", "DPI", "target"),
    ("disabled", "Disabled", "circle-slash"),
];

fn category(action: u8) -> Option<usize> {
    match action {
        1 => Some(4),
        13..=16 => Some(3),
        17 | 18 | 20 | 29..=38 => Some(1),
        21..=28 => Some(2),
        2..=10 | 40 | 41 | 48 | 52..=54 => Some(0),
        _ => None,
    }
}

fn action_name(action: u8) -> &'static str {
    ACTIONS
        .iter()
        .find(|(id, _)| *id == action)
        .map(|(_, name)| *name)
        .unwrap_or("Preserved firmware action")
}

// The SVG viewBox is 140 -8 320 616; use its coordinates for both labels and hit areas.
const MOUSE_SCALE: f32 = 400. / 616.;
fn mouse_x(x: f32) -> f32 {
    (x - 140.) * MOUSE_SCALE + (208. - 320. * MOUSE_SCALE) / 2.
}
fn mouse_y(y: f32) -> f32 {
    (y + 8.) * MOUSE_SCALE
}

fn assignment_trigger(id: impl Into<ElementId>) -> Button {
    Button::new(id)
        .ghost()
        .h(px(36.))
        .px(px(12.))
        .rounded(px(10.))
        .bg(recessed_fill())
        .border_1()
        .border_color(rgba(0xE0E4EB12))
}

impl Ui {
    pub(in crate::ui) fn select_button(
        &mut self,
        slot: usize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.button_slot = slot;
        self.button_options_open = false;
        self.set_editor_error(101, None);
        self.sync_button_fields(window, cx);
        cx.notify();
    }

    pub(in crate::ui) fn assign_button_action(
        &mut self,
        slot: usize,
        action: u8,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let changed = self.model.store.config.buttons[slot][0] != action;
        if changed {
            self.model.store.config.buttons[slot] = [action, 0, 0];
        }
        self.select_button(slot, window, cx);
        if changed {
            self.discrete(cx);
        }
    }

    fn assignment_label(&self, slot: usize) -> String {
        match self.model.store.config.buttons[slot] {
            [18, 0, id] | [19, 255, id] => self
                .model
                .store
                .config
                .macros
                .iter()
                .find(|m| m.id == id)
                .map(|m| m.name.clone())
                .unwrap_or_else(|| format!("Macro {id}")),
            [action, ..] => action_name(action).into(),
        }
    }

    fn assignment_menu(
        &self,
        button: Button,
        slot: usize,
        group: Option<usize>,
        cx: &Context<Self>,
    ) -> AnyElement {
        let binding = self.model.store.config.buttons[slot];
        let weak = cx.entity().downgrade();
        let macros: Vec<_> = self
            .model
            .store
            .config
            .macros
            .iter()
            .map(|m| {
                (
                    m.id,
                    m.name.clone(),
                    m.complete()
                        && m.events()
                            .all(|a| crate::device::playback::supported(a.key)),
                )
            })
            .collect();
        let allowed = matches!(slot, 0..=2 | 6 | 7)
            && (slot != 0
                || self.model.store.config.buttons[1..]
                    .iter()
                    .any(|b| b[0] == 2));
        button
            .dropdown_menu(move |mut menu, w, cx| {
                let build = weak.clone();
                let actions = move |mut menu: gpui_kit::component::menu::PopupMenu, g: usize| {
                    for &(code, label) in ACTIONS {
                        if code == 18 || category(code) != Some(g) {
                            continue;
                        }
                        let weak = build.clone();
                        menu = menu.item(
                            PopupMenuItem::new(label)
                                .checked(binding[0] == code)
                                .on_click(move |_, w, cx| {
                                    let _ = weak.update(cx, |s, cx| {
                                        s.assign_button_action(slot, code, w, cx)
                                    });
                                }),
                        );
                    }
                    menu.max_h(px(290.)).scrollable(true)
                };
                if let Some(g) = group {
                    if g != 5 {
                        return actions(menu, g);
                    }
                }
                if group.is_none() {
                    for (g, (_, label, _)) in CATEGORIES.iter().copied().enumerate() {
                        let actions = actions.clone();
                        menu = menu.submenu(label, w, cx, move |sub, _, _| actions(sub, g));
                    }
                }
                let weak = weak.clone();
                let choices = macros.clone();
                let library = move |mut sub: gpui_kit::component::menu::PopupMenu| {
                    if !allowed {
                        return sub.label("Keep a working Left Click assignment");
                    }
                    if choices.is_empty() {
                        return sub.label("Create a sequence in Macros");
                    }
                    sub = sub.label("Windows · app or tray required");
                    for (id, name, ready) in &choices {
                        let id = *id;
                        let weak = weak.clone();
                        sub = sub.item(
                            PopupMenuItem::new(format!("{}  ·  #{}", name, id))
                                .disabled(!*ready)
                                .checked(binding == [19, 255, id])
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
                                            s.assign_macro(slot, i, false, w, cx);
                                        }
                                    });
                                }),
                        );
                    }
                    sub.max_h(px(280.)).scrollable(true)
                };
                if group == Some(5) {
                    return library(menu);
                }
                if matches!(slot, 0..=2 | 6 | 7) {
                    menu = menu
                        .separator()
                        .submenu("Macros", w, cx, move |sub, _, _| library(sub));
                }
                menu
            })
            .into_any_element()
    }
    fn button_picture(&self, compact: bool, scale: f32, cx: &Context<Self>) -> Div {
        let width = if compact { 260. } else { 360. };
        let mut mouse = div()
            .w(px(208. * scale))
            .h(px(400. * scale))
            .relative()
            .child(
                img(SharedString::from(format!(
                    "ui/mouse-button-{}.png",
                    self.button_slot
                )))
                .size_full()
                .object_fit(ObjectFit::Contain),
            );
        // Put the wheel last so its expanded target wins over the two main buttons.
        for (id, label, x, y, w, h) in [
            (0, "Left Click", 164., 2., 135., 285.),
            (1, "Right Click", 301., 2., 135., 285.),
            (6, "Forward", 144., 198., 28., 88.),
            (7, "Back", 144., 289., 28., 90.),
            (2, "Middle Click", 278., 75., 44., 101.),
        ] {
            mouse = mouse.child(
                Button::new(SharedString::from(format!("mouse-map-{id}")))
                    .custom(component::button::ButtonCustomVariant::new(cx))
                    .absolute()
                    .left(px(mouse_x(x) * scale))
                    .top(px(mouse_y(y) * scale))
                    .w(px(w * MOUSE_SCALE * scale))
                    .h(px(h * MOUSE_SCALE * scale))
                    .p_0()
                    .bg(rgba(0x00000000))
                    .accessibility_label(format!("Select {label}"))
                    .on_click(cx.listener(move |s, _, w, cx| s.select_button(id, w, cx))),
            );
        }
        let mut picture = div()
            .w(px(width))
            .h(px(42. + 400. * scale))
            .relative()
            .flex_shrink_0()
            .child(
                div()
                    .absolute()
                    .left(px((width - 208. * scale) / 2.))
                    .top(px(40.))
                    .child(mouse),
            );
        for (id, label, left, top) in [
            (0, "Left Click", 0., 40. + mouse_y(145.) * scale - 12.),
            (
                1,
                "Right Click",
                width - if compact { 62. } else { 78. },
                40. + mouse_y(195.) * scale - 12.,
            ),
            (2, "Middle Click", (width - 94.) / 2., 4.),
            (6, "Forward", 0., 40. + mouse_y(242.) * scale - 12.),
            (7, "Back", 0., 40. + mouse_y(334.) * scale - 12.),
        ] {
            picture = picture.child(
                Button::new(SharedString::from(format!("mouse-callout-{id}")))
                    .ghost()
                    .absolute()
                    .left(px(left))
                    .top(px(top))
                    .h(px(24.))
                    .px(px(if compact { 6. } else { 10. }))
                    .rounded_full()
                    .bg(glass_fill())
                    .border_1()
                    .border_color(rgba(BORDER))
                    .when(self.button_slot == id, |b| {
                        b.bg(selected_fill()).border_color(rgb(LAVENDER_DEEP))
                    })
                    .child(
                        text(label)
                            .text_size(px(11.))
                            .font_weight(FontWeight::MEDIUM),
                    )
                    .accessibility_label(format!("Select {label}"))
                    .on_click(cx.listener(move |s, _, w, cx| s.select_button(id, w, cx))),
            );
        }
        picture
    }

    pub(in crate::ui) fn button_controls(
        &self,
        cx: &Context<Self>,
        compact: bool,
        height: f32,
    ) -> Div {
        let tight = height < 740.;
        let slot = self.model.store.config.buttons[self.button_slot];
        let name = SLOTS
            .iter()
            .find(|(id, _)| *id == self.button_slot)
            .map(|(_, name)| *name)
            .unwrap_or("Button");
        let subtitle = BUTTONS
            .iter()
            .find(|(id, _, _)| *id == self.button_slot)
            .map(|(_, _, subtitle)| *subtitle)
            .unwrap_or("ADDITIONAL FIRMWARE SLOT");
        let mut categories = div().flex().gap(px(if compact { 4. } else { 6. }));
        for (group, &(id, label, symbol)) in CATEGORIES.iter().enumerate() {
            categories = categories.child(
                div()
                    .flex_1()
                    .min_w_0()
                    .when(compact, |d| d.flex_grow([1., 1.3, 1., 0.8, 1.25][group]))
                    .child(
                        self.assignment_menu(
                            assignment_trigger(SharedString::from(format!("button-category-{id}")))
                                .w_full()
                                .h(px(30.))
                                .px(px(6.))
                                .rounded_full()
                                .when(category(slot[0]) == Some(group), |b| {
                                    b.bg(selected_fill()).border_color(rgb(LAVENDER_DEEP))
                                })
                                .accessibility_label(format!("Choose {label} action"))
                                .child(
                                    div()
                                        .flex()
                                        .items_center()
                                        .gap(px(4.))
                                        .when(!compact, |d| {
                                            d.child(icon(symbol, 12.).text_color(rgb(
                                                if category(slot[0]) == Some(group) {
                                                    LAVENDER
                                                } else {
                                                    FROST
                                                },
                                            )))
                                        })
                                        .child(text(label).text_size(px(11.))),
                                ),
                            self.button_slot,
                            Some(group),
                            cx,
                        ),
                    ),
            );
        }
        if matches!(self.button_slot, 0..=2 | 6 | 7) {
            categories = categories.child(
                self.assignment_menu(
                    assignment_trigger("button-category-macros")
                        .rounded_full()
                        .h(px(30.))
                        .px(px(9.))
                        .when(!compact, |b| b.child(icon("macro", 12.)))
                        .child(text("Macro").text_size(px(11.)))
                        .when(matches!(slot[0], 18 | 19), |b| {
                            b.bg(selected_fill()).border_color(rgb(LAVENDER_DEEP))
                        }),
                    self.button_slot,
                    Some(5),
                    cx,
                ),
            );
        }
        let inspector = panel()
            .p(px(if tight {
                10.
            } else if compact {
                14.
            } else {
                16.
            }))
            .gap(px(if tight { 6. } else { 10. }))
            .child(
                row()
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(12.))
                            .child(
                                div()
                                    .size(px(34.))
                                    .rounded_full()
                                    .bg(recessed_fill())
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .child(icon("mouse", 18.)),
                            )
                            .child(
                                div()
                                    .flex()
                                    .flex_col()
                                    .gap(px(3.))
                                    .child(
                                        text(name)
                                            .text_size(px(17.))
                                            .font_weight(FontWeight::SEMIBOLD),
                                    )
                                    .child(text(subtitle).text_size(px(9.)).text_color(rgb(MUTED))),
                            ),
                    )
                    .child(
                        Button::new("reset-button")
                            .ghost()
                            .label("Reset button")
                            .on_click(cx.listener(|s, _, w, cx| {
                                let i = s.button_slot;
                                s.model.store.config.buttons[i] =
                                    crate::protocol::default_buttons()[i];
                                s.model.rebind_macro = None;
                                s.select_button(i, w, cx);
                                s.discrete(cx);
                            })),
                    ),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(5.))
                    .when(!tight, |d| {
                        d.child(
                            text("Assigned action")
                                .text_size(px(11.))
                                .text_color(rgb(FROST)),
                        )
                    })
                    .child(
                        self.assignment_menu(
                            assignment_trigger("button-action")
                                .w_full()
                                .accessibility_label(format!(
                                    "Assigned action: {}",
                                    self.assignment_label(self.button_slot)
                                ))
                                .child(
                                    row()
                                        .w_full()
                                        .gap(px(8.))
                                        .child(
                                            div()
                                                .flex()
                                                .items_center()
                                                .gap(px(8.))
                                                .child(icon("mouse", 14.))
                                                .child(
                                                    text(self.assignment_label(self.button_slot))
                                                        .text_size(px(12.)),
                                                ),
                                        )
                                        .child(icon("chevron-down", 14.)),
                                ),
                            self.button_slot,
                            None,
                            cx,
                        ),
                    ),
            )
            .child(categories);
        let parameters = (self.button_options_open || matches!(slot[0], 17 | 18)) && slot[0] != 19;
        let extra_height =
            if parameters { 88. } else { 0. } + if self.button_options_open { 68. } else { 0. };
        let scale =
            ((height - 272. - extra_height) / 400.).clamp(0.50, if compact { 0.675 } else { 1. });
        let mut diagram = div()
            .w(px(if compact { 260. } else { 360. }))
            .flex_shrink_0()
            .flex()
            .flex_col()
            .gap(px(if tight { 7. } else { 10. }))
            .child(self.button_picture(compact, scale, cx));
        if parameters {
            diagram = diagram
                .child(
                    div().flex().gap(px(12.)).children(
                        ["Modifier mask", "HID usage / macro ID"]
                            .into_iter()
                            .enumerate()
                            .map(|(i, label)| {
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .flex()
                                    .flex_col()
                                    .gap(px(6.))
                                    .child(text(label).text_size(px(10.)).text_color(rgb(MUTED)))
                                    .child(Input::new(&self.button_fields[i]).aria_label(label))
                            }),
                    ),
                )
                .child(
                    text("Ctrl 1   ·   Shift 2   ·   Alt 4   ·   Win 8")
                        .text_size(px(11.))
                        .text_color(rgb(FROST)),
                );
        }
        let mut list = panel()
            .p(px(if tight {
                10.
            } else if compact {
                14.
            } else {
                16.
            }))
            .gap(px(if tight { 4. } else { 7. }))
            .child(
                row()
                    .mb(px(4.))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(8.))
                            .child(icon("layers", 16.))
                            .child(
                                text(if compact {
                                    "Assignments"
                                } else {
                                    "Button Assignment List"
                                })
                                .text_size(px(14.))
                                .font_weight(FontWeight::SEMIBOLD),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(4.))
                            .child(
                                Button::new("restore-buttons")
                                    .ghost()
                                    .label("Reset all")
                                    .tooltip("Restore default button assignments")
                                    .on_click(cx.listener(|s, _, w, cx| {
                                        s.model.store.config.buttons =
                                            crate::protocol::default_buttons();
                                        s.model.rebind_macro = None;
                                        s.select_button(0, w, cx);
                                        s.discrete(cx);
                                    })),
                            )
                            .child(
                                Button::new("button-options")
                                    .ghost()
                                    .h(px(26.))
                                    .px(px(6.))
                                    .accessibility_label("Advanced button options")
                                    .tooltip("Advanced button options")
                                    .child(text("···").text_color(rgb(MUTED)))
                                    .on_click(cx.listener(|s, _, _, cx| {
                                        s.button_options_open = !s.button_options_open;
                                        cx.notify();
                                    })),
                            ),
                    ),
            );
        for &(id, label, _) in BUTTONS {
            list = list.child(
                row()
                    .gap(px(8.))
                    .h(px(if tight { 32. } else { 40. }))
                    .pl(px(4.))
                    .pr(px(8.))
                    .rounded(px(10.))
                    .bg(recessed_fill())
                    .border_1()
                    .border_color(rgba(0xE0E4EB0C))
                    .when(self.button_slot == id, |d| {
                        d.bg(selected_fill()).border_color(rgba(0xB9A5F5A6))
                    })
                    .child(
                        Button::new(SharedString::from(format!("button-choice-{id}")))
                            .ghost()
                            .flex_1()
                            .min_w_0()
                            .h(px(if tight { 28. } else { 36. }))
                            .px(px(8.))
                            .justify_start()
                            .child(
                                div().w_full().flex().justify_start().child(
                                    text(label)
                                        .text_size(px(12.))
                                        .font_weight(FontWeight::MEDIUM),
                                ),
                            )
                            .on_click(cx.listener(move |s, _, w, cx| s.select_button(id, w, cx))),
                    )
                    .child(
                        self.assignment_menu(
                            assignment_trigger(SharedString::from(format!(
                                "button-row-action-{id}"
                            )))
                            .h(px(28.))
                            .w(px(148.))
                            .px(px(9.))
                            .rounded(px(7.))
                            .accessibility_label(format!("Assigned action for {label}"))
                            .child(
                                row()
                                    .w_full()
                                    .gap(px(6.))
                                    .child(
                                        text(self.assignment_label(id))
                                            .text_size(px(11.))
                                            .truncate(),
                                    )
                                    .child(icon("chevron-down", 12.)),
                            ),
                            id,
                            None,
                            cx,
                        ),
                    ),
            );
        }
        if self.button_options_open {
            diagram = diagram
                .child(
                    text("Additional firmware slots")
                        .text_size(px(11.))
                        .text_color(rgb(MUTED)),
                )
                .child(self.dropdown(
                    "button-slot",
                    name.into(),
                    SLOTS.iter().map(|(_, label)| label.to_string()).collect(),
                    cx,
                    |s, i, w, cx| s.select_button(SLOTS[i].0, w, cx),
                ));
        }
        div()
            .flex()
            .items_start()
            .gap(px(if compact { 16. } else { 24. }))
            .child(diagram)
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .gap(px(if tight { 10. } else { 14. }))
                    .child(inspector)
                    .child(list),
            )
    }
}

#[cfg(test)]
mod tests {
    use super::{ACTIONS, category};
    #[test]
    fn every_supported_assignment_has_a_category() {
        assert_eq!(ACTIONS.len(), 41);
        for &(code, _) in ACTIONS {
            assert!(category(code).is_some(), "Action {code} missing");
        }
        assert_eq!(category(255), None);
    }
}
