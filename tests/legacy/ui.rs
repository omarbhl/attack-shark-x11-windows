use super::{Page, Ui};
use gpui_kit::test::TestWindowExt;
use gpui_kit::{AppContext, Entity, SharedString, TestAppContext, VisualTestContext, px, size};
use std::{cell::RefCell, rc::Rc};
fn harness(cx: &mut TestAppContext) -> (Entity<Ui>, &mut VisualTestContext) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        super::theme::init(cx);
    });
    let holder: Rc<RefCell<Option<Entity<Ui>>>> = Rc::new(RefCell::new(None));
    let keep = holder.clone();
    let (_, cx) = cx.add_window_view(move |window, cx| {
        let ui = cx.new(|cx| Ui::new(window, cx));
        *keep.borrow_mut() = Some(ui.clone());
        gpui_kit::base::Root::new(ui, window, cx)
    });
    cx.simulate_resize(size(px(1280.), px(860.)));
    let ui = holder.borrow().as_ref().unwrap().clone();
    ui.update(cx, |s, _| {
        s.model.store.auto_apply = false;
        s.page = Page::Overview;
    });
    cx.update(|window, cx| window.render_frame(cx));
    (ui, cx)
}
#[gpui_kit::test]
fn navigation_and_all_feature_panels_render(cx: &mut TestAppContext) {
    let (ui, cx) = harness(cx);
    for (label, page) in [
        ("overview", Page::Overview),
        ("Device", Page::Device),
        ("Profiles", Page::Profiles),
    ] {
        cx.update(|window, cx| window.click(SharedString::from(format!("nav-{label}")), cx));
        assert!(ui.read_with(cx, |s, _| s.page == page));
        cx.update(|window, cx| window.render_frame(cx));
    }
    cx.update(|window, cx| window.click("nav-settings", cx));
    assert!(ui.read_with(cx, |s, _| s.page == Page::Settings));
}

#[gpui_kit::test]
fn overview_sliders_use_protocol_values_and_share_fields(cx: &mut TestAppContext) {
    let (ui, cx) = harness(cx);
    cx.update(|w, cx| w.click("nav-overview", cx));
    let (dpi, brightness) = ui.read_with(cx, |s, _| {
        (s.dpi_slider.clone(), s.brightness_slider.clone())
    });
    for (index, expected) in [(0., 50), (199., 10000), (200., 10100), (319., 22000)] {
        cx.update(|_, cx| {
            dpi.update(cx, |_, cx| {
                cx.emit(super::SliderEvent::Change(index.into()))
            })
        });
        ui.read_with(cx, |s, _| {
            assert_eq!(
                s.model.store.config.dpi[s.model.store.config.stage],
                expected
            );
            assert!(s.model.valid);
            assert_eq!(
                s.model.sequence, 0,
                "Offline slider edits never write to hardware"
            );
        });
    }
    cx.update(|_, cx| {
        brightness.update(cx, |_, cx| cx.emit(super::SliderEvent::Change(3f32.into())))
    });
    assert_eq!(ui.read_with(cx, |s, _| s.model.store.config.brightness), 3);
    cx.update(|w, cx| w.click(SharedString::from("stage-0"), cx));
    cx.update(|w, cx| w.render_frame(cx));
    ui.read_with(cx, |s, cx| {
        assert_eq!(s.model.store.config.stage, 0);
        let index = s.dpi_slider.read(cx).value().start() as usize;
        assert_eq!(
            crate::protocol::DPI_TABLE[index].0,
            s.model.store.config.dpi[0]
        );
    });
}
#[gpui_kit::test]
fn stage_polling_toggles_and_offline_apply(cx: &mut TestAppContext) {
    let (ui, cx) = harness(cx);
    cx.update(|w, cx| w.click(SharedString::from("stage-0"), cx));
    assert_eq!(ui.read_with(cx, |s, _| s.model.store.config.stage), 0);
    cx.update(|w, cx| w.click(SharedString::from("hz-250"), cx));
    assert_eq!(ui.read_with(cx, |s, _| s.model.store.config.polling), 250);
    cx.update(|w, cx| w.click("angle", cx));
    assert!(ui.read_with(cx, |s, _| s.model.store.config.angle_snap));
    cx.update(|w, cx| w.click("ripple", cx));
    assert!(ui.read_with(cx, |s, _| s.model.store.config.ripple));
    cx.update(|w, _| assert_eq!(w.find("apply").disabled(), Some(true)));
    cx.update(|w, cx| w.click("apply", cx));
    assert_eq!(ui.read_with(cx, |s, _| s.model.sequence), 0);
    assert!(ui.read_with(cx, |s, _| s.application_state().0 == "Mouse disconnected"));
}
#[gpui_kit::test]
fn keyboard_invalid_numeric_input_never_applies(cx: &mut TestAppContext) {
    let (ui, cx) = harness(cx);
    let field = ui.read_with(cx, |s, _| s.fields[0].clone());
    cx.update(|w, cx| field.update(cx, |s, cx| s.focus(w, cx)));
    cx.simulate_keystrokes("ctrl-a");
    cx.simulate_input("51");
    assert!(!ui.read_with(cx, |s, _| s.model.valid));
    cx.update(|w, _| assert_eq!(w.find("apply").disabled(), Some(true)));
    cx.update(|w, cx| w.click("apply", cx));
    assert_eq!(ui.read_with(cx, |s, _| s.model.sequence), 0);
    assert!(ui.read_with(cx, |s, _| s.application_state().0 == "Check your settings"));
    cx.update(|w, cx| field.update(cx, |s, cx| s.focus(w, cx)));
    cx.simulate_keystrokes("ctrl-a");
    cx.simulate_input("800");
    assert!(ui.read_with(cx, |s, _| s.model.valid));
    assert_eq!(ui.read_with(cx, |s, _| s.model.store.config.dpi[0]), 800);
}

#[gpui_kit::test]
fn every_numeric_field_rgb_and_revert(cx: &mut TestAppContext) {
    let (ui, cx) = harness(cx);
    for (index, value) in [
        "50", "12000", "12100", "20100", "22000", "50", "30", "60", "8", "1", "#12AB34",
    ]
    .iter()
    .enumerate()
    {
        let field = ui.read_with(cx, |s, _| s.fields[index].clone());
        cx.update(|w, cx| field.update(cx, |s, cx| s.set_value(*value, w, cx)));
        ui.update(cx, |s, cx| s.read_fields(cx));
        assert!(ui.read_with(cx, |s, _| s.model.valid), "field {index}");
    }
    let config = ui.read_with(cx, |s, _| s.model.store.config.clone());
    assert_eq!(config.dpi, [50, 12000, 12100, 20100, 22000]);
    assert_eq!(
        (
            config.debounce,
            config.sleep,
            config.deep_sleep,
            config.speed,
            config.brightness
        ),
        (50, 30, 60, 8, 1)
    );
    assert_eq!(config.rgb, [0x12, 0xab, 0x34]);
    cx.update(|w, cx| w.click("revert", cx));
    assert_eq!(
        ui.read_with(cx, |s, _| s.model.store.config.clone()),
        crate::protocol::Config::default()
    );
}

#[gpui_kit::test]
fn profiles_save_replace_cancel_and_delete(cx: &mut TestAppContext) {
    let (ui, cx) = harness(cx);
    cx.update(|w, cx| w.click(SharedString::from("nav-Profiles"), cx));
    let name = ui.read_with(cx, |s, _| s.fields[11].clone());
    cx.update(|w, cx| name.update(cx, |s, cx| s.set_value("Automation", w, cx)));
    cx.update(|w, cx| w.click("save-profile", cx));
    assert!(ui.read_with(cx, |s, _| s.model.store.profiles.contains_key("Automation")));
    ui.update(cx, |s, _| s.model.store.config.polling = 125);
    cx.update(|w, cx| w.click("save-profile", cx));
    cx.update(|w, cx| w.click("overwrite-no", cx));
    assert_eq!(
        ui.read_with(cx, |s, _| s.model.store.profiles["Automation"].polling),
        1000
    );
    cx.update(|w, cx| w.click("save-profile", cx));
    cx.update(|w, cx| w.click("overwrite-yes", cx));
    assert_eq!(
        ui.read_with(cx, |s, _| s.model.store.profiles["Automation"].polling),
        125
    );
    cx.update(|w, cx| w.click(SharedString::from("delete-Automation"), cx));
    cx.update(|w, cx| w.click("delete-no", cx));
    assert!(ui.read_with(cx, |s, _| s.model.store.profiles.contains_key("Automation")));
    cx.update(|w, cx| w.click(SharedString::from("delete-Automation"), cx));
    cx.update(|w, cx| w.click("delete-yes", cx));
    assert!(ui.read_with(cx, |s, _| s.model.store.profiles.is_empty()));
}

#[gpui_kit::test]
fn preferences_and_tray_stage_cycle(cx: &mut TestAppContext) {
    let (ui, cx) = harness(cx);
    cx.update(|w, cx| w.click("nav-settings", cx));
    cx.update(|w, cx| w.click("auto-apply", cx));
    assert!(ui.read_with(cx, |s, _| s.model.store.auto_apply));
    cx.update(|w, cx| w.click("close-tray", cx));
    assert!(!ui.read_with(cx, |s, _| s.model.store.close_to_tray));
    ui.update(cx, |s, _| s.model.store.config.stage = 4);
    ui.update(cx, |s, cx| s.model.next_stage(cx));
    assert_eq!(ui.read_with(cx, |s, _| s.model.store.config.stage), 0);
    assert!(ui.read_with(cx, |s, _| s.model.message.contains("Connect a mouse")));
    assert!(!ui.read_with(cx, |s, _| s.model.save_enabled));
}

#[gpui_kit::test]
fn lighting_and_preset_dropdowns(cx: &mut TestAppContext) {
    let (ui, cx) = harness(cx);
    cx.update(|w, cx| {
        w.scroll(
            "ripple",
            gpui_kit::ScrollDelta::Pixels(gpui_kit::point(px(0.), px(-450.))),
            cx,
        )
    });

    for mode in 0..7 {
        cx.update(|w, cx| w.click("effect", cx));
        for _ in 0..=mode {
            cx.simulate_keystrokes("down");
        }
        cx.simulate_keystrokes("enter");
        assert_eq!(ui.read_with(cx, |s, _| s.model.store.config.mode), mode);
    }
    cx.update(|w, cx| {
        w.scroll(
            "effect",
            gpui_kit::ScrollDelta::Pixels(gpui_kit::point(px(0.), px(2000.))),
            cx,
        )
    });
    for (i, name) in crate::profiles::PRESETS.iter().enumerate() {
        cx.update(|w, cx| w.click("profiles", cx));
        for _ in 0..=i {
            cx.simulate_keystrokes("down");
        }
        cx.simulate_keystrokes("enter");
        assert_eq!(
            ui.read_with(cx, |s, _| s.model.store.config.clone()),
            crate::profiles::preset(name).unwrap()
        );
    }
}

#[gpui_kit::test]
fn minimum_window_keeps_navigation_stages_and_footer_visible(cx: &mut TestAppContext) {
    let (_, cx) = harness(cx);
    for (width, height) in [(960., 720.), (1280., 860.)] {
        cx.simulate_resize(size(px(width), px(height)));
        cx.update(|w, cx| {
            w.render_frame(cx);
            for id in ["nav-settings", "stage-0", "stage-4", "apply", "revert"] {
                let element = w.find(id);
                assert!(element.visible(), "{id} at {width}");
                let b = element.bounds();
                assert!(
                    b.origin.x >= px(0.) && b.origin.x + b.size.width <= px(width),
                    "{id} horizontal overflow at {width}: {b:?}"
                );
                assert!(
                    b.origin.y + b.size.height <= px(height),
                    "{id} below footer at {height}"
                );
            }
        });
    }
}

#[gpui_kit::test]
fn mouse_image_choice_is_local_and_keeps_mouse_configuration(cx: &mut TestAppContext) {
    let (ui, cx) = harness(cx);
    let config = ui.read_with(cx, |s, _| s.model.store.config.clone());
    cx.update(|w, cx| w.click("nav-settings", cx));
    for (choice, expected) in [0, 2].into_iter().enumerate() {
        cx.update(|w, cx| w.click("mouse-image", cx));
        for _ in 0..=choice {
            cx.simulate_keystrokes("down");
        }
        cx.simulate_keystrokes("enter");
        ui.read_with(cx, |s, _| {
            assert_eq!(s.model.store.mouse_image, expected);
            assert_eq!(s.model.store.config, config);
            assert_eq!(s.model.sequence, 0);
            assert!(s.model.dirty_at.is_none());
        });
    }
    cx.update(|w, cx| w.click(SharedString::from("nav-overview"), cx));
    assert!(ui.read_with(cx, |s, _| s.page == Page::Overview
        && s.model.store.mouse_image == 2));
}

#[gpui_kit::test]
fn application_feedback_distinguishes_pending_confirmed_and_failed(cx: &mut TestAppContext) {
    let (ui, cx) = harness(cx);
    ui.update(cx, |s, _| {
        s.model.status.connected = Some(crate::device::DeviceEntry {
            path: "test-fixture".into(),
            name: "Test mouse".into(),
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
        assert_eq!(s.application_state().0, "Ready to apply");
        s.model.sequence = 1;
        assert_eq!(s.application_state().0, "Applying settings…");
        s.model.handled_result = 1;
        s.model.confirmed = Some(s.model.store.config.clone());
        assert_eq!(s.application_state().0, "Confirmed by mouse");
        s.model.status.result = Some((1, s.model.store.config.clone(), false));
        assert_eq!(s.application_state().0, "Mouse settings unconfirmed");
        s.model.apply();
        assert_eq!(
            s.model.sequence, 1,
            "Automatic edits must not requeue a quarantined write"
        );
    });
    cx.update(|w, cx| {
        w.render_frame(cx);
        assert_eq!(w.find("apply").disabled(), Some(true));
    });
}

#[test]
fn native_ui_exports_actual_rendered_frames() {
    let output = std::env::current_dir().unwrap().join("test-results/ui");
    std::fs::create_dir_all(&output).unwrap();
    let expected = output.clone();
    gpui_kit::application()
        .with_assets(crate::Assets)
        .run(move |cx| {
            gpui_kit::init(cx);
            super::theme::init(cx);
            let (window, ui) = gpui_kit::open_window(
                gpui_kit::WindowOptions {
                    show: false,
                    window_bounds: Some(gpui_kit::WindowBounds::Windowed(gpui_kit::Bounds::new(
                        gpui_kit::point(px(0.), px(0.)),
                        size(px(1280.), px(860.)),
                    ))),
                    ..Default::default()
                },
                cx,
                |w, cx| cx.new(|cx| Ui::new(w, cx)),
            )
            .unwrap();
            cx.spawn(async move |cx| {
                smol::Timer::after(std::time::Duration::from_millis(300)).await;
                for (width, height) in [(1280., 860.), (960., 720.)] {
                    window
                        .update(cx, |_, w, _| w.resize(size(px(width), px(height))))
                        .unwrap();
                    smol::Timer::after(std::time::Duration::from_millis(80)).await;
                    for (page, name) in [
                        (Page::Overview, "overview"),
                        (Page::Profiles, "profiles"),
                        (Page::Device, "device"),
                        (Page::Settings, "settings"),
                    ] {
                        ui.update(cx, |s, cx| {
                            s.page = page;
                            cx.notify();
                        });
                        window
                            .update(cx, |_, w, cx| {
                                w.refresh();
                                w.draw(cx).clear(cx);
                            })
                            .unwrap();
                        smol::Timer::after(std::time::Duration::from_millis(80)).await;
                        let path = output.join(format!("{name}-{width:.0}.png"));
                        window
                            .update(cx, |_, w, cx| {
                                w.refresh();
                                w.draw(cx).clear(cx);
                                w.render_to_image().unwrap().save(path).unwrap();
                            })
                            .unwrap();
                    }
                }
                for choice in [0, 2] {
                    ui.update(cx, |s, cx| {
                        s.page = Page::Overview;
                        s.model.store.mouse_image = choice;
                        cx.notify();
                    });
                    window
                        .update(cx, |_, w, cx| {
                            w.refresh();
                            w.draw(cx).clear(cx);
                        })
                        .unwrap();
                    smol::Timer::after(std::time::Duration::from_millis(120)).await;
                    window
                        .update(cx, |_, w, cx| {
                            w.refresh();
                            w.draw(cx).clear(cx);
                            w.render_to_image()
                                .unwrap()
                                .save(output.join(format!("mouse-choice-{choice}.png")))
                                .unwrap();
                        })
                        .unwrap();
                }
                cx.update(|cx| cx.quit());
            })
            .detach();
        });
    for width in [960, 1280] {
        for name in ["overview", "profiles", "device", "settings"] {
            assert!(expected.join(format!("{name}-{width}.png")).exists());
        }
    }
}
