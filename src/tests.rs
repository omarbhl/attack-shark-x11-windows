use crate::protocol::{ACTIONS, Config, DPI_VALUES, Input, Macro, MacroAction, parse};
fn sum(bytes: &[u8], start: usize, end: usize, offset: usize) {
    assert_eq!(
        bytes[start..=end].iter().map(|v| *v as u16).sum::<u16>(),
        u16::from_be_bytes([bytes[offset], bytes[offset + 1]])
    );
}
#[test]
fn every_dpi_value_and_slot_encodes_valid_checksums_and_independent_masks() {
    for stage in 0..8 {
        for &value in &DPI_VALUES {
            let mut c = Config::default();
            c.stage = stage;
            c.active_stages = 255;
            c.dpi = [800; 8];
            c.dpi[stage] = value;
            c.validate().unwrap();
            let p = c.dpi_report();
            assert_eq!(p.len(), 56);
            assert_eq!(p[24], stage as u8 + 1);
            assert_eq!(p[5], 255);
            assert_eq!(&p[25 + 3 * stage..28 + 3 * stage], &c.stage_colors[stage]);
            sum(&p, 3, 49, 50);
        }
    }
}
#[test]
fn debounce_all_even_values_use_reference_byte_ten_and_only_lighting_report() {
    let base = Config::default();
    for ms in (4..=50).step_by(2) {
        let mut c = base.clone();
        c.debounce = ms;
        c.validate().unwrap();
        let p = c.lighting_report();
        assert_eq!(p[10], ms / 2);
        sum(&p, 3, 10, 11);
        assert_eq!(
            c.changes(&base).iter().map(|p| p[0]).collect::<Vec<_>>(),
            if ms == 8 { vec![] } else { vec![5] }
        );
    }
    for ms in [0, 2, 3, 5, 49, 51, 255] {
        let mut c = base.clone();
        c.debounce = ms;
        assert!(c.validate().is_err());
    }
}
#[test]
fn all_effect_brightness_speed_sleep_and_deep_sleep_pack_reference_offsets() {
    let mut c = Config::default();
    c.rgb = [12, 34, 56];
    for mode in 0..7 {
        for brightness in 1..=8 {
            for speed in 1..=5 {
                for deep in [1, 15, 16, 31, 32, 47, 48, 60] {
                    c.mode = mode;
                    c.brightness = brightness;
                    c.speed = speed;
                    c.deep_sleep = deep;
                    let p = c.lighting_report();
                    assert_eq!(p[3], (mode as u8) << 4);
                    assert_eq!(p[4], (deep & 240) | speed);
                    assert_eq!(p[5], ((deep & 15) << 4) | brightness);
                    assert_eq!(&p[6..9], &[12, 34, 56]);
                    sum(&p, 3, 10, 11);
                }
            }
        }
    }
    for half in 1..=60 {
        c.sleep = half as f32 / 2.;
        assert_eq!(c.lighting_report()[9], half);
    }
}
#[test]
fn polling_and_all_button_actions_and_banks_have_reference_framing() {
    let base = Config::default();
    for (rate, code) in [(125, 8u8), (250, 4), (500, 2), (1000, 1)] {
        let mut c = base.clone();
        c.polling = rate;
        assert_eq!(c.reports()[2], vec![6, 9, 1, code, !code, 0, 0, 0, 0]);
    }
    for &(action, _) in ACTIONS {
        for slot in 0..18 {
            let mut c = base.clone();
            c.buttons[slot] = [action, 3, 4];
            c.validate().unwrap();
            let b = c.buttons_report();
            assert_eq!(&b[3 + slot * 3..6 + slot * 3], &[action, 3, 4]);
            sum(&b, 3, 56, 57);
        }
    }
    for bank in 1..=5 {
        let mut c = base.clone();
        c.profile = bank;
        c.profile_count = 5;
        c.validate().unwrap();
        assert_eq!(
            c.profile_report(),
            vec![12, 10, bank, !bank, 5, !5u8, 0, 0, 0, 0]
        );
        assert_eq!(c.changes(&base)[0][0], 12);
    }
}
#[test]
fn macro_modes_delays_capacity_and_pages_follow_reference() {
    for mode in 0..=2 {
        for delay in [10, 1270, 1280, 50000] {
            let m = Macro {
                mode,
                loops: 255,
                rgb: [1, 2, 3],
                actions: vec![MacroAction {
                    key: 4,
                    release: true,
                    delay,
                }],
                ..Macro::default()
            };
            let pages = m.reports().unwrap();
            assert_eq!(pages.len(), 3);
            for (i, p) in pages.iter().enumerate() {
                assert_eq!(p.len(), 64);
                assert_eq!(&p[..4], &[9, 64, 1, i as u8]);
            }
            assert_eq!(pages[0][4], mode);
            assert_eq!(&pages[0][5..8], &[1, 2, 3]);
            assert_eq!(pages[0][8], 255);
            assert_ne!(pages[0][30] & 128, 0);
        }
    }
    let mut m = Macro::default();
    m.actions = vec![
        MacroAction {
            key: 4,
            release: false,
            delay: 10
        };
        50
    ];
    assert!(m.reports().is_ok());
    m.actions.push(m.actions[0].clone());
    assert!(m.reports().is_err());
    for delay in [0, 9, 11, 50001] {
        m.actions = vec![MacroAction {
            key: 4,
            release: false,
            delay,
        }];
        assert!(m.reports().is_err());
    }
}
#[test]
fn battery_all_percentages_states_and_events_are_normalized_without_invented_acks() {
    for event in [64, 65] {
        for state in 1..=3 {
            for level in 0..=100 {
                assert!(
                    matches!(parse(&[3,85,event,state,level]),Some(Input::Battery(p,s)) if p==level&&s==state)
                );
            }
        }
    }
    assert!(parse(&[3, 85, 64, 1, 101]).is_none());
    for report in [4, 5, 6, 8, 9, 12] {
        assert!(matches!(parse(&[3,85,80,0,report]),Some(Input::Ack(r,true)) if r==report));
        assert!(matches!(
            parse(&[3, 85, 80, 1, report]),
            Some(Input::Ack(_, false))
        ));
    }
    for stage in 1..=8 {
        assert!(matches!(parse(&[3,85,16,stage,0]),Some(Input::Stage(s)) if s==stage as usize-1));
    }
    for bank in 0..5 {
        assert!(matches!(parse(&[3,85,128,bank,0]),Some(Input::Profile(p)) if p==bank+1));
    }
    for len in 0..5 {
        assert!(parse(&[3, 85, 80, 0, 4][..len]).is_none());
    }
}
#[test]
fn authorized_settings_decoder_accepts_fixtures_and_rejects_corruption_or_truncation() {
    let mut c = Config::default();
    c.dpi[..6].copy_from_slice(&[400, 800, 1600, 3200, 5000, 10000]);
    c.debounce = 12;
    c.deep_sleep = 32;
    let p = c.profile_report();
    let d = c.dpi_report();
    let l = c.lighting_report();
    let r = c.reports()[2].clone();
    let b = c.buttons_report();
    assert_eq!(
        crate::settings_read::decode_settings(&p, &d, &l, &r, &b).unwrap(),
        c
    );
    let mut corrupt = l.clone();
    corrupt[10] ^= 1;
    assert!(crate::settings_read::decode_settings(&p, &d, &corrupt, &r, &b).is_err());
    assert!(crate::settings_read::decode_settings(&p, &d[..24], &l, &r, &b).is_err());
    let mut bad = r.clone();
    bad[4] = bad[3];
    assert!(crate::settings_read::decode_settings(&p, &d, &l, &bad, &b).is_err());
}
#[test]
fn authorized_macro_decoder_checks_checksum_and_action_direction() {
    let mut p = vec![0u8; 131];
    p[0] = 9;
    p[1] = 131;
    p[2] = 1;
    p[3] = 2;
    p[4..7].copy_from_slice(&[1, 2, 3]);
    p[7] = 4;
    p[8..12].copy_from_slice(b"Test");
    p[28] = 1;
    p[29] = 128 | 10;
    p[30] = 4;
    let sum: u16 = p[3..129].iter().map(|v| *v as u16).sum();
    p[129..131].copy_from_slice(&sum.to_le_bytes());
    let m = crate::settings_read::decode_macro(&p).unwrap();
    assert_eq!(m.name, "Test");
    assert_eq!(m.actions[0].delay, 100);
    assert!(m.actions[0].release);
    p[30] ^= 1;
    assert!(crate::settings_read::decode_macro(&p).is_err());
    assert!(crate::settings_read::decode_macro(&p[..20]).is_err());
}
#[test]
fn profiles_presets_atomic_storage_migration_and_corrupt_data_preservation() {
    use crate::profiles::{PRESETS, Store, preset, profile_name};
    for name in PRESETS {
        preset(name).unwrap().validate().unwrap();
        assert!(profile_name(name).is_err());
    }
    for name in ["", "../bad", "a/b", "a.b"] {
        assert!(profile_name(name).is_err());
    }
    assert_eq!(profile_name("  My profile  ").unwrap(), "My profile");
    let dir = std::env::temp_dir().join(format!(
        "attackshark-x11-windows-tests-{}",
        std::process::id()
    ));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("settings.json");
    let mut s = Store::default();
    assert!(!s.numeric_tray_icon);
    s.numeric_tray_icon = true;
    s.tray_colors = [0xABCDEF, 0xFFBB55, 0xCC1122, 0x11BB77];
    s.mouse_image = 2;
    s.profiles.insert("Test".into(), s.config.clone());
    s.save_to(&path).unwrap();
    let got = Store::load_from(&path).unwrap();
    assert_eq!(got.config, s.config);
    assert_eq!(got.profiles, s.profiles);
    assert!(got.numeric_tray_icon);
    assert_eq!(got.tray_colors, s.tray_colors);
    assert!(got.side_artwork().contains("black"));
    let mut value = serde_json::to_value(&s).unwrap();
    value.as_object_mut().unwrap().remove("numeric_tray_icon");
    value.as_object_mut().unwrap().remove("tray_colors");
    value["version"] = 1.into();
    value["config"]["dpi"] = serde_json::json!([400, 800, 1600, 3200, 6400]);
    std::fs::write(&path, serde_json::to_vec(&value).unwrap()).unwrap();
    assert_eq!(Store::load_from(&path).unwrap().config.active_stages, 31);
    assert!(!Store::load_from(&path).unwrap().numeric_tray_icon);
    assert_eq!(
        Store::load_from(&path).unwrap().tray_colors,
        crate::profiles::TRAY_COLORS
    );
    std::fs::write(&path, b"broken").unwrap();
    assert!(Store::load_from(&path).is_err());
    assert_eq!(std::fs::read(&path).unwrap(), b"broken");
    std::fs::remove_file(&path).unwrap();
    std::fs::remove_dir(&dir).unwrap();
}
#[test]
fn renamed_app_migrates_settings_without_overwriting_existing_or_corrupt_files() {
    use crate::profiles::Store;
    let dir =
        std::env::temp_dir().join(format!("attackshark-x11-migration-{}", std::process::id()));
    let legacy = dir.join("legacy.json");
    let current = dir.join("v2/settings.json");
    let mut settings = Store::default();
    settings.numeric_tray_icon = true;
    settings.mouse_image = 2;
    settings.close_to_tray = false;
    settings
        .profiles
        .insert("Saved profile".into(), settings.config.clone());
    settings.save_to(&legacy).unwrap();
    let original = std::fs::read(&legacy).unwrap();
    let migrated = Store::load_with_legacy(&current, &legacy).unwrap();
    assert_eq!(
        serde_json::to_value(migrated).unwrap(),
        serde_json::to_value(&settings).unwrap()
    );
    assert_eq!(std::fs::read(&legacy).unwrap(), original);
    std::fs::write(&legacy, b"broken legacy").unwrap();
    assert!(
        Store::load_with_legacy(&current, &legacy)
            .unwrap()
            .numeric_tray_icon
    );
    std::fs::write(&current, b"broken current").unwrap();
    assert!(Store::load_with_legacy(&current, &legacy).is_err());
    assert_eq!(std::fs::read(&current).unwrap(), b"broken current");
    std::fs::remove_file(&current).unwrap();
    assert!(Store::load_with_legacy(&current, &legacy).is_err());
    assert!(!current.exists());
    std::fs::remove_file(&legacy).unwrap();
    assert!(Store::load_with_legacy(&current, &legacy).is_ok());
    assert!(!current.exists());
    std::fs::remove_dir(dir.join("v2")).unwrap();
    std::fs::remove_dir(dir).unwrap();
}

#[test]
fn custom_percentage_colors_leave_logo_and_unknown_states_alone() {
    use crate::icon::{TrayState::*, tray_icon};
    let palette = [0x123456, 0x345678, 0x987654, 0xBC1234];
    for (state, i) in [
        (Level(0), 2),
        (Level(5), 2),
        (Level(6), 1),
        (Level(20), 1),
        (Level(21), 0),
        (Level(100), 0),
        (Charging(Some(17)), 3),
    ] {
        assert_eq!(state.percentage_color(palette), Some(palette[i]));
        assert_ne!(
            tray_icon(state, true, palette).unwrap(),
            tray_icon(state, true, crate::profiles::TRAY_COLORS).unwrap()
        );
        assert_eq!(
            tray_icon(state, false, palette).unwrap(),
            tray_icon(state, false, crate::profiles::TRAY_COLORS).unwrap()
        );
    }
    for state in [Disconnected, Unknown, Charging(None)] {
        assert_eq!(state.percentage_color(palette), None);
    }
}

#[test]
fn all_tray_battery_artwork_and_state_assets_render() {
    use crate::icon::TrayState;
    let tray_icon =
        |state, numeric| crate::icon::tray_icon(state, numeric, crate::profiles::TRAY_COLORS);
    assert_ne!(
        tray_icon(TrayState::Level(87), false).unwrap(),
        tray_icon(TrayState::Level(87), true).unwrap()
    );
    assert_ne!(
        tray_icon(TrayState::Charging(Some(87)), true).unwrap(),
        tray_icon(TrayState::Charging(Some(88)), true).unwrap()
    );
    assert_eq!(
        tray_icon(TrayState::Charging(Some(87)), false).unwrap(),
        tray_icon(TrayState::Charging(Some(88)), false).unwrap()
    );
    for numeric in [false, true] {
        for level in 0..=100 {
            assert!(tray_icon(TrayState::Level(level), numeric).is_ok());
            assert!(tray_icon(TrayState::Charging(Some(level)), numeric).is_ok());
        }
        for state in [
            TrayState::Disconnected,
            TrayState::Charging(None),
            TrayState::Unknown,
            TrayState::Level(255),
            TrayState::Charging(Some(255)),
        ] {
            assert!(tray_icon(state, numeric).is_ok());
        }
    }
}
#[test]
fn invalid_setting_domains_never_produce_a_valid_configuration() {
    let edits: [fn(&mut Config); 13] = [
        |c| c.active_stages = 0,
        |c| c.stage = 8,
        |c| c.profile = 0,
        |c| c.profile_count = 6,
        |c| c.indicator = 0,
        |c| c.mode = 7,
        |c| c.polling = 2000,
        |c| c.dpi[0] = 51,
        |c| c.speed = 6,
        |c| c.brightness = 0,
        |c| c.sleep = f32::NAN,
        |c| c.deep_sleep = 61,
        |c| c.buttons[0][0] = 255,
    ];
    for edit in edits {
        let mut c = Config::default();
        edit(&mut c);
        assert!(c.validate().is_err());
    }
    for m in [
        Macro {
            mode: 3,
            ..Macro::default()
        },
        Macro {
            loops: 0,
            ..Macro::default()
        },
        Macro {
            name: "x".repeat(21),
            ..Macro::default()
        },
    ] {
        assert!(m.reports().is_err());
    }
}
