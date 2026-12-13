use super::{Page, Ui};
use gpui_kit::test::TestWindowExt;
use gpui_kit::{AppContext, Entity, SharedString, TestAppContext, VisualTestContext, px, size};
use std::{cell::RefCell, rc::Rc};

#[gpui_kit::test]
fn refreshing_macro_and_button_editors_never_schedules_a_write(cx: &mut TestAppContext) {
    let (ui, cx) = harness(cx);
    ui.update_in(cx, |s, w, cx| {
        s.model.store.config.macros = vec![crate::protocol::Macro {
            id: 7,
            name: "Saved macro".into(),
            rgb: [12, 34, 56],
            ..Default::default()
        }];
        s.model.store.config.buttons[0] = [17, 3, 4];
        s.model.store.selected_profile = "Saved profile".into();
        s.model.dirty_at = None;
        s.sync_macro_fields(w, cx);
        s.sync_sliders(w, cx);
    });
    cx.update(|w, cx| w.render_frame(cx));
    ui.read_with(cx, |s, _| {
        assert!(
            s.model.dirty_at.is_none(),
            "programmatic macro refresh scheduled a write"
        );
        assert_eq!(s.model.store.selected_profile, "Saved profile");
    });
}

#[gpui_kit::test]
fn readback_refresh_resets_editor_indices_and_updates_button_fields(cx: &mut TestAppContext) {
    let (ui, cx) = harness(cx);
    ui.update_in(cx, |s, w, cx| {
        s.model.macro_index = 99;
        s.dpi_editor = 7;
        s.model.store.config.stage = 2;
        s.model.store.config.buttons[0] = [17, 5, 6];
        s.sync_fields(w, cx);
        s.sync_macro_fields(w, cx);
        s.model.dirty_at = None;
    });
    cx.update(|w, cx| w.render_frame(cx));
    ui.read_with(cx, |s, cx| {
        assert_eq!(s.model.macro_index, 0);
        assert_eq!(s.dpi_editor, 2);
        assert_eq!(s.button_fields[0].read(cx).value().as_ref(), "5");
        assert_eq!(s.button_fields[1].read(cx).value().as_ref(), "6");
        assert!(s.model.dirty_at.is_none());
    });
}

#[gpui_kit::test]
fn typing_a_macro_read_target_never_edits_or_uploads_a_definition(cx: &mut TestAppContext) {
    let (ui, cx) = harness(cx);
    ui.update_in(cx, |s, w, cx| {
        s.model.store.config.macros = vec![crate::protocol::Macro::default()];
        s.sync_macro_fields(w, cx);
        s.page = Page::Macros;
        s.macro_editor.advanced = true;
        s.model.dirty_at = None;
        s.model.status.connected = Some(crate::device::DeviceEntry {
            path: "test-no-hid".into(),
            name: "Simulated mouse".into(),
            wired: false,
            pid: 0xfa60,
            caps: crate::platform::HidCapabilities {
                page: 11,
                usage: 0,
                input: 0,
                output: 0,
                feature: 134,
            },
        });
        s.macro_read_id.update(cx, |f, cx| {
            f.set_value("7", w, cx);
            cx.emit(super::InputEvent::Change);
        });
    });
    assert!(ui.read_with(cx, |s, _| s.model.dirty_at.is_none()));
    cx.update(|w, cx| w.render_frame(cx));
    cx.update(|w, cx| w.click("read-macro", cx));
    ui.read_with(cx, |s, _| {
        assert_eq!(s.model.store.config.macros[0].id, 1);
        assert_eq!(s.model.sequence, 0);
        assert!(s.model.device.is_reading());
        assert!(s.model.message.contains("macro 7"));
        assert!(s.model.device.take_test_job().is_none());
    });
}

#[gpui_kit::test]
fn macro_and_button_errors_block_unrelated_edits_until_they_are_corrected(cx: &mut TestAppContext) {
    let (ui, cx) = harness(cx);
    ui.update_in(cx, |s, w, cx| {
        s.model.store.config.macros = vec![crate::protocol::Macro::default()];
        s.sync_macro_fields(w, cx);
        s.macro_fields[2].update(cx, |f, cx| f.set_value("0", w, cx));
        s.edit_macro(cx);
    });
    assert!(!ui.read_with(cx, |s, _| s.model.valid));
    field(&ui, 8, "20", cx);
    assert!(!ui.read_with(cx, |s, _| s.model.valid));
    ui.update_in(cx, |s, w, cx| {
        s.macro_fields[2].update(cx, |f, cx| f.set_value("1", w, cx));
        s.edit_macro(cx);
    });
    assert!(ui.read_with(cx, |s, _| s.model.valid));
    assert!(ui.read_with(cx, |s, _| s.model.dirty_at.is_some()));
    ui.update_in(cx, |s, w, cx| {
        s.button_fields[0].update(cx, |f, cx| {
            f.set_value("bad", w, cx);
            cx.emit(super::InputEvent::Change);
        })
    });
    assert!(!ui.read_with(cx, |s, _| s.model.valid));
    field(&ui, 8, "22", cx);
    assert!(!ui.read_with(cx, |s, _| s.model.valid));
    ui.update_in(cx, |s, w, cx| {
        s.button_fields[0].update(cx, |f, cx| {
            f.set_value("0", w, cx);
            cx.emit(super::InputEvent::Change);
        })
    });
    assert!(ui.read_with(cx, |s, _| s.model.valid));
    assert!(ui.read_with(cx, |s, _| s.model.dirty_at.is_some()));
}

#[gpui_kit::test]
fn profile_replace_rechecks_invalid_drafts_and_save_failure_stays_visible(cx: &mut TestAppContext) {
    let (ui, cx) = harness(cx);
    let before = ui.read_with(cx, |s, _| s.model.store.config.clone());
    ui.update(cx, |s, cx| {
        s.page = Page::Profiles;
        s.model
            .store
            .profiles
            .insert("Saved".into(), before.clone());
        s.overwrite = Some("Saved".into());
        s.model.valid = false;
        cx.notify();
    });
    cx.update(|w, cx| w.render_frame(cx));
    cx.update(|w, cx| w.click("overwrite-yes", cx));
    assert_eq!(
        ui.read_with(cx, |s, _| s.model.store.profiles["Saved"].clone()),
        before
    );
    assert!(ui.read_with(cx, |s, _| s.overwrite.is_some()));
    ui.update_in(cx, |s, w, cx| {
        s.model.valid = true;
        s.fields[14].update(cx, |f, cx| f.set_value("New", w, cx));
    });
    cx.update(|w, cx| w.click("save-profile", cx));
    assert!(ui.read_with(cx, |s, _| s.model.message.contains("memory")));
}

fn harness(cx: &mut TestAppContext) -> (Entity<Ui>, &mut VisualTestContext) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        super::theme::init(cx);
    });
    let holder = Rc::new(RefCell::new(None));
    let keep = holder.clone();
    let (_, cx) = cx.add_window_view(move |window, cx| {
        let ui = cx.new(|cx| Ui::new(window, cx));
        *keep.borrow_mut() = Some(ui.clone());
        gpui_kit::base::Root::new(ui, window, cx)
    });
    cx.simulate_resize(size(px(1360.), px(900.)));
    cx.update(|w, cx| w.render_frame(cx));
    (holder.borrow().as_ref().unwrap().clone(), cx)
}
#[gpui_kit::test]
fn updater_controls_fit_and_skip_is_local(cx: &mut TestAppContext) {
    let (ui, cx) = harness(cx);
    ui.update(cx, |s, cx| {
        s.page = Page::Settings;
        s.model.updates.offer = Some(crate::updates::preview());
        cx.notify();
    });
    for (width, height) in [(1360., 768.), (1100., 720.)] {
        cx.simulate_resize(size(px(width), px(height)));
        cx.update(|w, cx| {
            w.render_frame(cx);
            for id in [
                "update-check",
                "update-now",
                "release-notes",
                "update-skip",
                "auto-updates",
            ] {
                let control = w.find(id);
                let bounds = control.bounds();
                assert!(
                    control.visible()
                        && bounds.right() <= px(width)
                        && bounds.bottom() <= px(height),
                    "{id} {bounds:?}"
                );
            }
        });
    }
    cx.update(|w, cx| {
        w.click("update-skip", cx);
        w.render_frame(cx);
    });
    ui.read_with(cx, |s, _| {
        assert_eq!(s.model.store.skipped_version.as_deref(), Some("1.1.1"));
        assert!(s.model.updates.offer.is_none());
        assert!(s.model.device.take_test_job().is_none());
    });
}
fn field(ui: &Entity<Ui>, index: usize, value: &str, cx: &mut VisualTestContext) {
    ui.update_in(cx, |s, w, cx| {
        s.fields[index].update(cx, |f, cx| f.set_value(value, w, cx));
        s.read_field(index, cx);
        cx.notify();
    });
}
#[gpui_kit::test]
fn gui_rapid_dpi_and_polling_use_the_same_model_actions_as_popup(cx: &mut TestAppContext) {
    let (ui, cx) = harness(cx);
    let mut popup = crate::model::Model::new();
    for stage in [0, 2, 1, 4, 3, 1, 0, 5, 2] {
        cx.update(|w, cx| w.click(SharedString::from(format!("dpi-slot-{stage}")), cx));
        popup.select_stage(stage);
        assert_eq!(
            ui.read_with(cx, |s, _| s.model.store.config.clone()),
            popup.store.config
        );
        cx.update(|w, cx| w.render_frame(cx));
    }
    for rate in [125, 1000, 250, 500, 1000, 125] {
        cx.update(|w, cx| w.click(SharedString::from(format!("hz-{rate}")), cx));
        popup.set_polling_rate(rate);
        assert_eq!(
            ui.read_with(cx, |s, _| s.model.store.config.clone()),
            popup.store.config
        );
        cx.update(|w, cx| w.render_frame(cx));
    }
    assert_eq!(ui.read_with(cx, |s, _| s.model.sequence), 0);
}

#[gpui_kit::test]
fn lunar_mouse_callouts_select_without_reassigning_hardware(cx: &mut TestAppContext) {
    let (ui, cx) = harness(cx);
    let before = ui.read_with(cx, |s, _| s.model.store.config.clone());
    cx.update(|w, cx| {
        w.click("nav-buttons", cx);
        w.render_frame(cx);
        w.click("mouse-callout-7", cx);
    });
    assert_eq!(ui.read_with(cx, |s, _| s.button_slot), 7);
    for slot in [0, 1, 2, 6, 7] {
        cx.update(|w, cx| {
            w.render_frame(cx);
            w.click(SharedString::from(format!("mouse-map-{slot}")), cx);
        });
        assert_eq!(ui.read_with(cx, |s, _| s.button_slot), slot);
    }
    assert_eq!(
        ui.read_with(cx, |s, _| s.model.store.config.clone()),
        before
    );
}

#[gpui_kit::test]
fn assignments_fit_without_scroll_or_banner_shift(cx: &mut TestAppContext) {
    let (ui, cx) = harness(cx);
    cx.update(|w, cx| w.click("nav-buttons", cx));
    for (width, height) in [
        (960., 640.),
        (1200., 640.),
        (1100., 740.),
        (1360., 768.),
        (1920., 1080.),
    ] {
        cx.simulate_resize(size(px(width), px(height)));
        ui.update(cx, |s, cx| {
            s.button_options_open = true;
            s.model.message.clear();
            s.model.valid = true;
            cx.notify();
        });
        let anchor = cx.update(|w, cx| {
            w.render_frame(cx);
            w.find("button-action").bounds()
        });
        ui.update(cx, |s, cx| {
            s.model.valid = false;
            s.model.message = "Long validation message ".repeat(12);
            cx.notify();
        });
        cx.update(|w, cx| {
            w.render_frame(cx);
            assert_eq!(anchor, w.find("button-action").bounds());
            for id in [
                "button-slot",
                "button-action",
                "button-category-macros",
                "button-row-action-7",
                "button-choice-7",
                "button-options",
                "reset-button",
                "restore-buttons",
                "mouse-callout-1",
                "header-settings",
            ] {
                let b = w.find(id).bounds();
                assert!(
                    b.origin.x >= px(0.)
                        && b.origin.y >= px(0.)
                        && b.origin.x + b.size.width <= px(width - 8.)
                        && b.origin.y + b.size.height <= px(height - 24.)
                        && b.size.height >= px(22.),
                    "{width}x{height} {id} {b:?}"
                );
            }
            w.click("button-choice-7", cx);
            w.render_frame(cx);
        });
        ui.read_with(cx, |s, _| assert_eq!(s.button_slot, 7));
    }
    cx.update(|w, cx| {
        w.click("sync-details", cx);
        w.render_frame(cx);
    });
    ui.read_with(cx, |s, _| assert!(s.page == Page::Device));
}
#[gpui_kit::test]
fn button_side_labels_align_with_the_actual_svg_targets(cx: &mut TestAppContext) {
    let (_, cx) = harness(cx);
    cx.simulate_resize(size(px(1360.), px(768.)));
    cx.update(|w, cx| {
        w.click("nav-buttons", cx);
        w.render_frame(cx);
        for slot in [6, 7] {
            let label = w
                .find(SharedString::from(format!("mouse-callout-{slot}")))
                .bounds();
            let target = w
                .find(SharedString::from(format!("mouse-map-{slot}")))
                .bounds();
            assert!(
                ((label.origin.y + label.size.height / 2.)
                    - (target.origin.y + target.size.height / 2.))
                    .abs()
                    < px(1.)
            );
        }
        assert!(w.find("mouse-map-6").bounds().origin.y < w.find("mouse-map-7").bounds().origin.y);
        assert!(w.try_find("restore-buttons").is_some());
        assert!(w.try_find("reset-button").is_some());
        assert!(w.try_find("button-category-macros").is_some());
        for slot in [0, 1, 2, 6, 7] {
            assert!(
                w.try_find(SharedString::from(format!("button-row-action-{slot}")))
                    .is_some()
            );
        }
        w.click("button-options", cx);
        w.render_frame(cx);
        assert!(w.try_find("restore-buttons").is_some());
        assert!(w.try_find("button-slot").is_some());
    });
}

#[gpui_kit::test]
fn row_assignments_edit_only_the_target_and_preserve_parameters(cx: &mut TestAppContext) {
    let (ui, cx) = harness(cx);
    let before = ui.read_with(cx, |s, _| s.model.store.config.buttons);
    ui.update_in(cx, |s, w, cx| {
        s.assign_button_action(7, 17, w, cx);
        assert_eq!(s.button_slot, 7);
        for (slot, original) in before.iter().enumerate() {
            if slot == 7 {
                assert_eq!(
                    s.model.store.config.buttons[slot],
                    [17, original[1], original[2]]
                );
            } else {
                assert_eq!(s.model.store.config.buttons[slot], *original);
            }
        }
        s.model.dirty_at = None;
        s.assign_button_action(7, 17, w, cx);
        assert!(
            s.model.dirty_at.is_none(),
            "Re-selecting the same action scheduled a write"
        );
    });
}

#[gpui_kit::test]
fn focused_macro_recording_commits_only_when_stopped(cx: &mut TestAppContext) {
    use gpui_kit::{KeyDownEvent, KeyUpEvent, Keystroke, PlatformInput};
    let (ui, cx) = harness(cx);
    ui.update_in(cx, |s, w, cx| {
        s.model.store.config.macros = vec![crate::protocol::Macro::default()];
        s.model.macro_index = 0;
        s.sync_macro_fields(w, cx);
    });
    cx.update(|w, cx| {
        w.click("nav-macros", cx);
        w.render_frame(cx);
        w.click("macro-record-toggle", cx);
        w.render_frame(cx);
        w.dispatch_event(
            PlatformInput::KeyDown(KeyDownEvent {
                keystroke: Keystroke::parse("a").unwrap(),
                is_held: false,
                prefer_character_input: false,
            }),
            cx,
        );
        w.dispatch_event(
            PlatformInput::KeyUp(KeyUpEvent {
                keystroke: Keystroke::parse("a").unwrap(),
            }),
            cx,
        );
    });
    assert!(ui.read_with(cx, |s, _| s.model.store.config.macros[0].actions.is_empty()));
    assert_eq!(
        ui.read_with(cx, |s, _| s.recording.as_ref().unwrap().actions.len()),
        2
    );
    cx.update(|w, cx| w.click("macro-record-toggle", cx));
    let actions = ui.read_with(cx, |s, _| s.model.store.config.macros[0].actions.clone());
    assert_eq!(actions.len(), 2);
    assert_eq!(actions[0].key, 4);
    assert!(!actions[0].release);
    assert!(actions[1].release);
}

#[gpui_kit::test]
fn leaving_macro_page_discards_uncommitted_recording(cx: &mut TestAppContext) {
    let (ui, cx) = harness(cx);
    ui.update_in(cx, |s, w, cx| {
        s.model.store.config.macros = vec![crate::protocol::Macro::default()];
        s.sync_macro_fields(w, cx);
    });
    let before = ui.read_with(cx, |s, _| s.model.store.config.clone());
    cx.update(|w, cx| {
        w.click("nav-macros", cx);
        w.render_frame(cx);
        w.click("macro-record-toggle", cx);
        w.click("nav-overview", cx);
    });
    assert!(ui.read_with(cx, |s, _| s.recording.is_none()));
    assert_eq!(
        ui.read_with(cx, |s, _| s.model.store.config.clone()),
        before
    );
}
#[gpui_kit::test]
fn debounce_edits_preserve_newer_settings_not_stale_cached_fields(cx: &mut TestAppContext) {
    let (ui, cx) = harness(cx);
    ui.update(cx, |s, _| {
        s.model.store.config.dpi[1] = 6400;
        s.model.store.config.brightness = 3;
        s.model.store.config.rgb = [12, 34, 56];
    });
    let before = ui.read_with(cx, |s, _| s.model.store.config.clone());
    for ms in (4..=50).step_by(2) {
        field(&ui, 8, &ms.to_string(), cx);
        ui.read_with(cx, |s, _| {
            let mut expected = before.clone();
            expected.debounce = ms;
            assert_eq!(s.model.store.config, expected);
            assert!(s.model.valid);
            assert_eq!(
                s.model
                    .store
                    .config
                    .changes(&before)
                    .iter()
                    .map(|p| p[0])
                    .collect::<Vec<_>>(),
                if ms == before.debounce {
                    vec![]
                } else {
                    vec![5]
                }
            );
        });
    }
}
#[gpui_kit::test]
fn invalid_input_stays_blocked_until_that_field_is_corrected(cx: &mut TestAppContext) {
    let (ui, cx) = harness(cx);
    field(&ui, 8, "5", cx);
    assert!(!ui.read_with(cx, |s, _| s.model.valid));
    field(&ui, 9, "2", cx);
    assert!(!ui.read_with(cx, |s, _| s.model.valid));
    field(&ui, 8, "10", cx);
    assert!(ui.read_with(cx, |s, _| s.model.valid));
    assert_eq!(ui.read_with(cx, |s, _| s.model.store.config.sleep), 2.);
}
#[gpui_kit::test]
fn every_numeric_and_hex_field_uses_existing_validation(cx: &mut TestAppContext) {
    let (ui, cx) = harness(cx);
    for (index, value) in [
        (0, "400"),
        (1, "800"),
        (2, "1600"),
        (3, "3200"),
        (4, "6400"),
        (5, "22000"),
        (6, "0"),
        (7, "0"),
        (8, "12"),
        (9, "3.5"),
        (10, "32"),
        (11, "5"),
        (12, "4"),
        (13, "#A1B2C3"),
    ] {
        field(&ui, index, value, cx);
        assert!(ui.read_with(cx, |s, _| s.model.valid), "field {index}");
    }
    assert_eq!(
        ui.read_with(cx, |s, _| s.model.store.config.rgb),
        [161, 178, 195]
    );
    for (index, value) in [
        (0, "49"),
        (8, "3"),
        (9, "1.2"),
        (10, "0"),
        (11, "6"),
        (12, "9"),
        (13, "#zzzzzz"),
    ] {
        ui.update_in(cx, |s, w, cx| s.sync_fields(w, cx));
        field(&ui, index, value, cx);
        assert!(!ui.read_with(cx, |s, _| s.model.valid), "field {index}");
    }
}
#[gpui_kit::test]
fn tracking_and_light_switches_reverse_without_losing_settings(cx: &mut TestAppContext) {
    let (ui, cx) = harness(cx);
    for id in ["angle", "ripple", "all-lights-off"] {
        if id == "all-lights-off" {
            cx.update(|w, cx| w.click("nav-lighting", cx));
            cx.update(|w, cx| w.render_frame(cx));
        }
        let before = ui.read_with(cx, |s, _| s.model.store.config.clone());
        cx.update(|w, cx| w.click(id, cx));
        cx.update(|w, cx| w.render_frame(cx));
        if id == "angle" {
            ui.read_with(cx, |s, _| {
                let config = &s.model.store.config;
                assert_eq!(config.angle_snap, !before.angle_snap);
                assert_eq!(config.ripple, before.ripple);
                assert_eq!(config.changes(&before), vec![config.dpi_report()]);
                assert!(s.model.dirty_at.is_some());
            });
        }
        cx.update(|w, cx| w.click(id, cx));
        cx.update(|w, cx| w.render_frame(cx));
        assert_eq!(
            ui.read_with(cx, |s, _| s.model.store.config.clone()),
            before
        );
    }
    cx.update(|_, cx| {
        use gpui_kit::component::ActiveTheme;
        assert_ne!(cx.theme().primary, cx.theme().switch_thumb);
        assert_ne!(cx.theme().switch, cx.theme().switch_thumb);
        assert_ne!(cx.theme().primary, cx.theme().switch);
    });
}
#[gpui_kit::test]
fn navigation_and_profile_creation_work_at_default_size(cx: &mut TestAppContext) {
    let (ui, cx) = harness(cx);
    for (id, page) in [
        ("nav-lighting", Page::Lighting),
        ("nav-buttons", Page::Buttons),
        ("nav-macros", Page::Macros),
        ("nav-tray-icon", Page::TrayIcon),
        ("nav-Device", Page::Device),
        ("nav-Profiles", Page::Profiles),
        ("nav-settings", Page::Settings),
        ("nav-overview", Page::Overview),
    ] {
        cx.update(|w, cx| w.click(id, cx));
        cx.update(|w, cx| w.render_frame(cx));
        assert!(ui.read_with(cx, |s, _| s.page == page));
    }
    cx.update(|w, cx| w.click("nav-Profiles", cx));
    cx.update(|w, cx| w.render_frame(cx));
    ui.update_in(cx, |s, w, cx| {
        s.fields[14].update(cx, |f, cx| f.set_value("Test profile", w, cx))
    });
    cx.update(|w, cx| w.click("save-profile", cx));
    assert!(ui.read_with(cx, |s, _| {
        s.model.store.profiles.contains_key("Test profile")
    }));
}
#[gpui_kit::test]
fn rapid_gui_edits_wait_behind_the_in_flight_batch(cx: &mut TestAppContext) {
    let (ui, cx) = harness(cx);
    ui.update(cx, |s, _| {
        s.model.status.connected = Some(crate::device::DeviceEntry {
            path: "mock-no-hardware".into(),
            name: "Test".into(),
            wired: false,
            pid: 0xfa60,
            caps: crate::platform::HidCapabilities {
                page: 11,
                usage: 0,
                input: 0,
                output: 0,
                feature: 134,
            },
        });
        s.model.set_polling_rate(500);
        s.model.apply();
        assert_eq!(s.model.in_flight, Some(1));
    });
    for stage in [0, 2, 1, 4, 0, 3] {
        cx.update(|w, cx| w.click(SharedString::from(format!("dpi-slot-{stage}")), cx));
        ui.update(cx, |s, _| s.model.apply());
        assert_eq!(ui.read_with(cx, |s, _| s.model.sequence), 1);
        assert_eq!(ui.read_with(cx, |s, _| s.model.store.config.stage), stage);
        cx.update(|w, cx| w.render_frame(cx));
    }
}
#[gpui_kit::test]
fn programmatic_form_refresh_does_not_schedule_settings_or_invalidate_debounce(
    cx: &mut TestAppContext,
) {
    let (ui, cx) = harness(cx);
    field(&ui, 8, "20", cx);
    ui.update_in(cx, |s, w, cx| {
        s.model.dirty_at = None;
        s.sync_fields(w, cx);
        s.sync_sliders(w, cx);
    });
    cx.update(|w, cx| w.render_frame(cx));
    assert_eq!(ui.read_with(cx, |s, _| s.model.store.config.debounce), 20);
    assert!(ui.read_with(cx, |s, _| s.model.dirty_at.is_none()));
}
#[gpui_kit::test]
fn macro_editor_and_button_parameter_fields_work_without_device(cx: &mut TestAppContext) {
    let (ui, cx) = harness(cx);
    ui.update_in(cx, |s, w, cx| {
        s.model
            .store
            .config
            .macros
            .push(crate::protocol::Macro::default());
        s.sync_macro_fields(w, cx);
        for (index, value) in [(0, "7"), (1, "Test Macro"), (2, "3")] {
            s.macro_fields[index].update(cx, |f, cx| f.set_value(value, w, cx));
        }
        s.edit_macro(cx);
    });
    ui.read_with(cx, |s, _| {
        let m = &s.model.store.config.macros[0];
        assert_eq!((m.id, m.loops), (7, 3));
        assert_eq!(m.name, "Test Macro");
    });
    ui.update_in(cx, |s, w, cx| {
        s.button_fields[0].update(cx, |f, cx| f.set_value("3", w, cx));
        s.button_fields[1].update(cx, |f, cx| {
            f.set_value("4", w, cx);
            cx.emit(super::InputEvent::Change);
        });
    });
    assert_eq!(
        ui.read_with(cx, |s, _| s.model.store.config.buttons[0]),
        [2, 3, 4]
    );
}

#[gpui_kit::test]
fn macro_studio_edits_validate_and_undo_without_touching_other_settings(cx: &mut TestAppContext) {
    let (ui, cx) = harness(cx);
    ui.update_in(cx, |s, w, cx| {
        s.model.store.config.macros = vec![crate::protocol::Macro::default()];
        let buttons = s.model.store.config.buttons;
        s.sync_macro_fields(w, cx);
        s.insert_macro_action(false, true, cx);
        s.insert_macro_action(true, true, cx);
        assert_eq!(s.model.store.config.macros[0].actions.len(), 2);
        assert!(s.model.store.config.macros[0].actions[1].release);
        s.select_macro_row(1, w, cx);
        s.mutate_macro_action("up", w, cx);
        assert!(s.model.store.config.macros[0].actions[0].release);
        s.mutate_macro_action("copy", w, cx);
        assert_eq!(s.model.store.config.macros[0].actions.len(), 3);
        s.macro_history(false, w, cx);
        assert_eq!(s.model.store.config.macros[0].actions.len(), 2);
        s.macro_history(true, w, cx);
        assert_eq!(s.model.store.config.macros[0].actions.len(), 3);
        s.select_macro_row(0, w, cx);
        s.macro_fields[4].update(cx, |f, cx| f.set_value("11", w, cx));
        s.edit_selected_macro_action(cx);
        assert!(!s.model.valid);
        assert_eq!(s.model.store.config.macros[0].actions[0].delay, 100);
        s.macro_fields[4].update(cx, |f, cx| f.set_value("200", w, cx));
        s.edit_selected_macro_action(cx);
        assert!(s.model.valid);
        assert_eq!(s.model.store.config.macros[0].actions[0].delay, 200);
        let before = s.model.store.config.macros.clone();
        let mut oversized = before.clone();
        oversized[0].actions = vec![
            crate::protocol::MacroAction {
                key: 4,
                release: false,
                delay: 100
            };
            51
        ];
        assert!(!s.commit_macros(oversized, 0, cx));
        assert_eq!(s.model.store.config.macros, before);
        assert_eq!(s.model.store.config.buttons, buttons);
    });
}

#[gpui_kit::test]
fn macro_library_duplicate_delete_and_history_preserve_boundaries(cx: &mut TestAppContext) {
    let (ui, cx) = harness(cx);
    ui.update_in(cx, |s, w, cx| {
        s.model.store.config.macros = vec![crate::protocol::Macro {
            id: 7,
            name: "長い名前長い".into(),
            ..Default::default()
        }];
        s.new_macro(true, w, cx);
        let clone = &s.model.store.config.macros[1];
        assert_ne!(clone.id, 7);
        assert!(clone.name.len() <= 20);
        clone.reports().unwrap();
        s.delete_local_macro(w, cx);
        assert_eq!(s.model.store.config.macros.len(), 1);
        s.macro_history(false, w, cx);
        assert_eq!(s.model.store.config.macros.len(), 2);
        // A read/profile replacement must not be overwritten by stale Undo.
        s.model.store.config.macros[0].name = "External read".into();
        s.macro_history(false, w, cx);
        assert_eq!(s.model.store.config.macros[0].name, "External read");
    });
}

#[gpui_kit::test]
fn macro_library_search_filters_without_writing(cx: &mut TestAppContext) {
    let (ui, cx) = harness(cx);
    ui.update_in(cx, |s, w, cx| {
        s.model.store.config.macros = vec![
            crate::protocol::Macro {
                id: 1,
                name: "Rapid Fire".into(),
                ..Default::default()
            },
            crate::protocol::Macro {
                id: 2,
                name: "Workspace".into(),
                ..Default::default()
            },
        ];
        s.page = Page::Macros;
        s.model.dirty_at = None;
        s.macro_search
            .update(cx, |f, cx| f.set_value("RAPID", w, cx));
    });
    cx.update(|w, cx| {
        w.render_frame(cx);
        assert!(w.try_find("macro-library-0").is_some());
        assert!(w.try_find("macro-library-1").is_none());
    });
    assert!(ui.read_with(cx, |s, _| s.model.dirty_at.is_none()));
}

#[gpui_kit::test]
fn macro_studio_footer_and_advanced_read_fit_both_viewports(cx: &mut TestAppContext) {
    let (ui, cx) = harness(cx);
    ui.update_in(cx, |s, w, cx| {
        s.model.store.config.macros = vec![crate::protocol::Macro::default()];
        s.select_macro(0, w, cx);
        s.page = Page::Macros;
    });
    for (width, height) in [(1360., 768.), (960., 640.)] {
        cx.simulate_resize(size(px(width), px(height)));
        cx.update(|w, cx| {
            w.render_frame(cx);
            let footer = w.find("macro-advanced").bounds();
            assert!(footer.origin.y + footer.size.height <= px(height));
            w.click("macro-advanced", cx);
            w.render_frame(cx);
            let read = w.find("read-macro").bounds();
            assert!(
                read.origin.y + read.size.height <= px(height),
                "Read control clipped at {width}x{height}"
            );
            w.click("macro-advanced", cx);
            w.render_frame(cx);
        });
    }
}

#[gpui_kit::test]
fn macro_binding_only_changes_the_requested_physical_button(cx: &mut TestAppContext) {
    let (ui, cx) = harness(cx);
    ui.update_in(cx, |s, w, cx| {
        s.model.store.config.macros = vec![crate::protocol::Macro {
            id: 7,
            actions: [false, true]
                .map(|release| crate::protocol::MacroAction {
                    key: 4,
                    delay: 50,
                    release,
                })
                .to_vec(),
            ..Default::default()
        }];
        let before = s.model.store.config.clone();
        s.bind_macro(7, w, cx);
        let mut expected = before;
        expected.buttons[7] = [19, 255, 7];
        assert_eq!(s.model.store.config, expected);
        s.model.confirmed = Some(expected.clone());
        s.model.dirty_at = None;
        s.bind_macro(7, w, cx);
        assert!(s.model.dirty_at.is_none());
        s.bind_macro(17, w, cx);
        assert_eq!(s.model.store.config, expected);
    });
}
#[gpui_kit::test]
fn timed_macro_controls_and_resets_preserve_library(cx: &mut TestAppContext) {
    let (ui, cx) = harness(cx);
    ui.update_in(cx, |s, w, cx| {
        s.model.store.config.macros = vec![crate::protocol::Macro {
            id: 2,
            mode: 2,
            actions: [false, true]
                .map(|release| crate::protocol::MacroAction {
                    key: 241,
                    delay: 50,
                    release,
                })
                .to_vec(),
            ..Default::default()
        }];
        s.sync_macro_fields(w, cx);
        s.assign_macro(7, 0, false, w, cx);
        s.assign_macro(6, 0, false, w, cx);
    });
    cx.update(|w, cx| {
        w.click("nav-macros", cx);
        w.render_frame(cx);
        assert!(w.try_find("macro-cps").is_some());
        w.click("nav-buttons", cx);
        w.render_frame(cx);
        w.click("reset-button", cx);
        w.render_frame(cx);
    });
    ui.read_with(cx, |s, _| {
        assert_eq!(s.model.store.config.buttons[6], [6, 0, 0]);
        assert_eq!(s.model.store.config.buttons[7], [19, 255, 2]);
    });
    cx.update(|w, cx| w.click("restore-buttons", cx));
    ui.read_with(cx, |s, _| {
        assert_eq!(
            s.model.store.config.buttons,
            crate::protocol::default_buttons()
        );
        assert_eq!(s.model.store.config.macros.len(), 1);
    });
}
#[gpui_kit::test]
fn sliders_and_color_pickers_edit_only_their_owned_setting(cx: &mut TestAppContext) {
    let (ui, cx) = harness(cx);
    let dpi = ui.read_with(cx, |s, _| s.dpi_slider.clone());
    for (index, expected) in [(0., 50), (199., 10000), (200., 10100), (349., 25000)] {
        cx.update(|_, cx| {
            dpi.update(cx, |_, cx| {
                cx.emit(super::SliderEvent::Change(index.into()))
            })
        });
        assert_eq!(
            ui.read_with(cx, |s, _| s.model.store.config.dpi
                [s.model.store.config.stage]),
            expected
        );
    }
    let before = ui.read_with(cx, |s, _| s.model.store.config.clone());
    let color = ui.read_with(cx, |s, _| s.color_picker.clone());
    cx.update(|_, cx| {
        color.update(cx, |_, cx| {
            cx.emit(super::ColorPickerEvent::Change(Some(
                gpui_kit::rgb(0x123456).into(),
            )))
        })
    });
    ui.read_with(cx, |s, _| {
        let mut expected = before.clone();
        expected.rgb = [18, 52, 86];
        assert_eq!(s.model.store.config, expected);
    });
    let stage = ui.read_with(cx, |s, _| s.stage_pickers[2].clone());
    cx.update(|_, cx| {
        stage.update(cx, |_, cx| {
            cx.emit(super::ColorPickerEvent::Change(Some(
                gpui_kit::rgb(0xabcdef).into(),
            )))
        })
    });
    assert_eq!(
        ui.read_with(cx, |s, _| s.model.store.config.stage_colors[2]),
        [171, 205, 239]
    );
}
#[gpui_kit::test]
fn disabled_stage_editing_and_zero_slot_enabling_keep_one_valid_active_stage(
    cx: &mut TestAppContext,
) {
    let (ui, cx) = harness(cx);
    cx.update(|w, cx| w.click("dpi-slot-6", cx));
    cx.update(|w, cx| w.render_frame(cx));
    assert_eq!(ui.read_with(cx, |s, _| s.model.store.config.stage), 1);
    cx.update(|w, cx| w.click("edited-stage-enabled", cx));
    ui.read_with(cx, |s, _| {
        assert_eq!(s.model.store.config.dpi[6], 50);
        assert_ne!(s.model.store.config.active_stages & 64, 0);
        assert!(s.model.store.config.validate().is_ok());
    });
}
#[gpui_kit::test]
fn dpi_controls_and_navigation_fit_minimum_default_and_large_windows(cx: &mut TestAppContext) {
    let (_, cx) = harness(cx);
    for (width, height) in [(960., 640.), (1360., 900.), (1920., 1080.)] {
        cx.simulate_resize(size(px(width), px(height)));
        cx.update(|w, cx| {
            w.render_frame(cx);
            for id in [
                "nav-settings",
                "dpi-slot-0",
                "dpi-slot-7",
                "edited-stage-enabled",
            ] {
                let element = w.find(id);
                let b = element.bounds();
                assert!(element.visible(), "{id} at {width}x{height}");
                assert!(
                    b.origin.x >= px(0.) && b.origin.x + b.size.width <= px(width),
                    "horizontal overflow {id}: {b:?}"
                );
                assert!(
                    b.origin.y >= px(0.) && b.origin.y + b.size.height <= px(height),
                    "vertical overflow {id}: {b:?}"
                );
            }
        });
    }
}
#[gpui_kit::test]
fn numeric_tray_icon_preference_is_local_and_reversible(cx: &mut TestAppContext) {
    let (ui, cx) = harness(cx);
    let config = ui.read_with(cx, |s, _| s.model.store.config.clone());
    cx.update(|w, cx| w.click("nav-tray-icon", cx));
    cx.update(|w, cx| w.render_frame(cx));
    assert!(!ui.read_with(cx, |s, _| s.model.store.numeric_tray_icon));
    cx.update(|w, cx| w.click("numeric-tray-icon", cx));
    cx.update(|w, cx| w.render_frame(cx));
    assert!(ui.read_with(cx, |s, _| s.model.store.numeric_tray_icon));
    ui.update(cx, |s, cx| {
        s.tray_pickers[0].update(cx, |_, cx| {
            cx.emit(super::ColorPickerEvent::Change(Some(
                gpui_kit::rgb(0x12ABCD).into(),
            )))
        });
    });
    assert_eq!(
        ui.read_with(cx, |s, _| s.model.store.tray_colors[0]),
        0x12ABCD
    );
    cx.update(|w, cx| {
        w.render_frame(cx);
        w.click("reset-tray-colors", cx);
        w.render_frame(cx);
    });
    assert_eq!(
        ui.read_with(cx, |s, _| s.model.store.tray_colors),
        crate::profiles::TRAY_COLORS
    );
    cx.update(|w, cx| w.click("numeric-tray-icon", cx));
    assert!(!ui.read_with(cx, |s, _| s.model.store.numeric_tray_icon));
    assert_eq!(
        ui.read_with(cx, |s, _| s.model.store.config.clone()),
        config
    );
    assert_eq!(ui.read_with(cx, |s, _| s.model.sequence), 0);
    assert!(ui.read_with(cx, |s, _| s.model.dirty_at.is_none()));
}

#[gpui_kit::test]
fn close_to_tray_preference_is_local_and_reversible(cx: &mut TestAppContext) {
    let (ui, cx) = harness(cx);
    cx.update(|w, cx| w.click("nav-tray-icon", cx));
    cx.update(|w, cx| w.render_frame(cx));
    let before = ui.read_with(cx, |s, _| s.model.store.close_to_tray);
    cx.update(|w, cx| w.click("close-tray", cx));
    cx.update(|w, cx| w.render_frame(cx));
    assert_ne!(ui.read_with(cx, |s, _| s.model.store.close_to_tray), before);
    cx.update(|w, cx| w.click("close-tray", cx));
    assert_eq!(ui.read_with(cx, |s, _| s.model.store.close_to_tray), before);
    assert_eq!(ui.read_with(cx, |s, _| s.model.sequence), 0);
}

#[gpui_kit::test]
fn dedicated_sidebar_pages_remove_editors_from_overview_and_route_popup_shortcuts(
    cx: &mut TestAppContext,
) {
    let (ui, cx) = harness(cx);
    for id in [
        "all-lights-off",
        "restore-buttons",
        "new-macro",
        "close-tray",
    ] {
        cx.update(|w, _| {
            assert!(
                gpui_kit::base::test_support::find(w, &[], &id.into()).is_none(),
                "{id} remains on Overview"
            )
        });
    }
    for (navigation, control) in [
        ("nav-lighting", "all-lights-off"),
        ("nav-buttons", "button-action"),
        ("nav-macros", "macro-type-0"),
        ("nav-tray-icon", "close-tray"),
    ] {
        cx.update(|w, cx| w.click(navigation, cx));
        cx.update(|w, cx| w.render_frame(cx));
        cx.update(|w, _| {
            assert!(
                gpui_kit::base::test_support::find(w, &[], &control.into()).is_some(),
                "missing {control}"
            )
        });
    }
    ui.update(cx, |s, cx| {
        s.open_section(Some(super::QuickSection::Macros), cx)
    });
    assert!(ui.read_with(cx, |s, _| s.page == Page::Macros));
    ui.update(cx, |s, cx| {
        s.open_section(Some(super::QuickSection::Settings), cx)
    });
    assert!(ui.read_with(cx, |s, _| s.page == Page::Settings));
    ui.update(cx, |s, cx| s.open_section(None, cx));
    assert!(ui.read_with(cx, |s, _| s.page == Page::Overview));
}
#[gpui_kit::test]
fn reference_overview_fits_every_panel_at_default_size(cx: &mut TestAppContext) {
    let (_, cx) = harness(cx);
    cx.simulate_resize(size(px(1360.), px(768.)));
    cx.update(|w, cx| {
        w.render_frame(cx);
        assert!(w.try_find("overview-profile").is_none());
        let polling = w.find("hz-1000").bounds();
        let sleep = w.find("sleep-duration").bounds();
        assert!(
            polling.origin.x + polling.size.width < sleep.origin.x,
            "Response and power controls must be in separate columns"
        );
        assert!(
            (polling.origin.y - sleep.origin.y).abs() < px(80.),
            "Response and power controls must share the same row"
        );
        for id in [
            "dpi-slot-7",
            "dpi-plus",
            "edited-stage-enabled",
            "hz-1000",
            "debounce-time",
            "sleep-duration",
            "deep-sleep-duration",
        ] {
            let element = w.find(id);
            let b = element.bounds();
            assert!(element.visible(), "{id} hidden");
            assert!(
                b.origin.x >= px(0.) && b.origin.x + b.size.width <= px(1360.),
                "{id} horizontal crop: {b:?}"
            );
            assert!(
                b.origin.y >= px(0.) && b.origin.y + b.size.height <= px(752.),
                "{id} vertical crop: {b:?}"
            );
        }
    });
}

#[gpui_kit::test]
fn battery_colors_distinguish_charge_warning_and_stale_states(cx: &mut TestAppContext) {
    use super::theme::{BATTERY_CHARGED, BATTERY_CHARGING, CAUTION, DANGER, SILVER, SNOW};
    let (ui, cx) = harness(cx);
    ui.update(cx, |s, _| {
        s.model.status.connected = Some(crate::device::DeviceEntry {
            path: "test-no-hid".into(),
            name: "Simulated mouse".into(),
            wired: false,
            pid: 0xfa60,
            caps: crate::platform::HidCapabilities {
                page: 11,
                usage: 0,
                input: 0,
                output: 0,
                feature: 134,
            },
        });
        s.model.status.battery_seen = Some(std::time::Instant::now());
        for (state, percent, expected) in [
            (3, 50, BATTERY_CHARGING),
            (2, 100, BATTERY_CHARGED),
            (1, 5, DANGER),
            (1, 20, CAUTION),
            (1, 50, SNOW),
        ] {
            s.model.status.battery_state = Some(state);
            s.model.status.battery = Some(percent);
            assert_eq!(s.battery_color(), expected);
        }
        s.model.status.battery_seen =
            Some(std::time::Instant::now() - std::time::Duration::from_secs(61));
        assert_eq!(s.battery_color(), SILVER);
        s.model.status.connected = None;
        assert_eq!(s.battery_color(), SILVER);
        assert_eq!(s.model.sequence, 0);
    });
}
#[gpui_kit::test]
fn dpi_gauge_buttons_step_supported_values_and_edit_the_selected_slot(cx: &mut TestAppContext) {
    let (ui, cx) = harness(cx);
    for (start, up, down) in [(50, 100, 50), (10000, 10100, 10000), (24900, 25000, 24900)] {
        field(&ui, 1, &start.to_string(), cx);
        cx.update(|w, cx| w.render_frame(cx));
        cx.update(|w, cx| w.click("dpi-plus", cx));
        assert_eq!(ui.read_with(cx, |s, _| s.model.store.config.dpi[1]), up);
        cx.update(|w, cx| w.render_frame(cx));
        cx.update(|w, cx| w.click("dpi-minus", cx));
        assert_eq!(ui.read_with(cx, |s, _| s.model.store.config.dpi[1]), down);
    }
    cx.update(|w, cx| w.click("dpi-slot-6", cx));
    cx.update(|w, cx| w.render_frame(cx));
    let active = ui.read_with(cx, |s, _| s.model.store.config.stage);
    cx.update(|w, cx| w.click("dpi-plus", cx));
    ui.read_with(cx, |s, _| {
        assert_eq!(s.model.store.config.dpi[6], 50);
        assert_eq!(s.model.store.config.stage, active);
        assert_eq!(s.model.store.config.active_stages & 64, 0);
    });
}

#[gpui_kit::test]
fn sequence_timeline_fits_and_saves_all_phases(cx: &mut TestAppContext) {
    let (ui, cx) = harness(cx);
    cx.simulate_resize(size(px(960.), px(640.)));
    cx.update(|w, cx| {
        w.render_frame(cx);
        w.click("nav-macros", cx);
        w.render_frame(cx);
        w.click("macro-type-3", cx);
        w.render_frame(cx);
    });
    ui.update_in(cx, |s, w, cx| {
        for phase in 0..3 {
            s.macro_editor.phase = phase;
            s.append_pair(4 + phase as u8, w, cx);
        }
        s.update_sequence(cx, |m| m.standard_delay = Some(25));
        let m = &s.model.store.config.macros[0];
        assert!(m.complete() && !m.onboard_compatible());
        assert_eq!(m.events().count(), 6);
        assert_eq!(
            *m,
            serde_json::from_str::<crate::protocol::Macro>(&serde_json::to_string(m).unwrap())
                .unwrap()
        );
    });
    cx.update(|w, cx| {
        w.render_frame(cx);
        let footer = w.find("macro-save").bounds();
        assert!(
            footer.origin.y + footer.size.height <= px(640.)
                && footer.origin.x + footer.size.width <= px(960.),
            "{footer:?}"
        );
        w.click("macro-undo", cx);
        w.render_frame(cx);
    });
    ui.read_with(cx, |s, _| {
        assert_eq!(s.model.store.config.macros[0].standard_delay, None);
        assert!(s.model.valid, "{}", s.model.message);
    });
    cx.update(|w, cx| {
        w.render_frame(cx);
        w.click("macro-save", cx);
        w.render_frame(cx);
    });
    assert!(ui.read_with(cx, |s, _| s.macro_editor.library));
    cx.update(|w, cx| {
        w.click("macro-library-0", cx);
        w.render_frame(cx);
    });
    ui.update_in(cx, |s, w, cx| s.append_pair(7, w, cx));
    cx.update(|w, cx| {
        w.render_frame(cx);
        w.click("macro-reset", cx);
        w.render_frame(cx);
    });
    ui.read_with(cx, |s, _| {
        assert_eq!(s.model.store.config.macros[0].events().count(), 6)
    });
}

#[gpui_kit::test]
fn local_profiles_keep_onboard_banks_and_presets_keep_bindings(cx: &mut TestAppContext) {
    let (ui, cx) = harness(cx);
    ui.update_in(cx, |s, w, cx| {
        let c = &mut s.model.store.config;
        c.profile = 2;
        c.profile_count = 3;
        c.macros = vec![crate::protocol::Macro::default()];
        c.buttons[7] = [19, 255, 1];
        let before = c.clone();
        s.load_profile(crate::profiles::PRESETS[0], w, cx);
        assert_eq!(s.model.store.selected_profile, crate::profiles::PRESETS[0]);
        let c = &s.model.store.config;
        assert_eq!(c.macros, before.macros);
        assert_eq!(c.buttons, before.buttons);
        s.model
            .store
            .profiles
            .insert("Work".into(), Default::default());
        s.load_profile("Work", w, cx);
        let c = &s.model.store.config;
        assert_eq!((c.profile, c.profile_count), (2, 3));
        assert_eq!(s.model.store.selected_profile, "Work");
        s.page = Page::Profiles;
        s.rename_profile = Some("Work".into());
        s.fields[14].update(cx, |f, cx| f.set_value("Focus", w, cx));
        cx.notify();
    });
    cx.update(|w, cx| {
        w.render_frame(cx);
        w.click("save-profile", cx);
        w.render_frame(cx);
    });
    ui.read_with(cx, |s, _| {
        assert_eq!(s.model.store.selected_profile, "Focus");
        assert!(s.model.store.profiles.contains_key("Focus"));
        assert!(!s.model.store.profiles.contains_key("Work"));
    });
}
