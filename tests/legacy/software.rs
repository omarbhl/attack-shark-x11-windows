use crate::{
    profiles::{self, Store},
    protocol::{Config, DPI_TABLE, Input, parse},
};
fn hex(s: &str) -> Vec<u8> {
    s.split_whitespace()
        .map(|v| u8::from_str_radix(v, 16).unwrap())
        .collect()
}

#[test]
fn default_packets_match_reference_fixtures() {
    let c = Config::default();
    let reports = c.reports();
    assert_eq!(
        reports[0],
        hex(
            "04 38 01 00 00 1F 20 20 09 12 25 4B 75 81 00 00 00 00 00 00 00 01 00 00 03 FF 00 00 00 FF 00 00 00 FF FF FF 00 00 FF FF FF 00 FF FF 80 00 FF FF FF 02 0F 59 00 00 00 00"
        )
    );
    assert_eq!(
        reports[1],
        hex("05 0F 01 10 01 A8 FF 00 00 0A 04 01 C6 00 00")
    );
    assert_eq!(reports[2], hex("06 09 01 01 FE 00 00 00 00"));
    assert_eq!(reports[3].len(), 59);
    assert_eq!(&reports[3][..3], &[8, 59, 1]);
    assert_eq!(reports[3][58], 0x3e);
    for (offset, code) in [
        (3, 2),
        (6, 3),
        (9, 4),
        (18, 13),
        (21, 6),
        (24, 5),
        (51, 9),
        (54, 10),
    ] {
        assert_eq!(reports[3][offset], code);
    }
}
#[test]
fn all_320_dpi_codes_all_stages_and_range_flags() {
    assert_eq!(DPI_TABLE.len(), 320);
    for (i, &(dpi, code)) in DPI_TABLE.iter().enumerate() {
        if i > 0 {
            assert!(dpi > DPI_TABLE[i - 1].0);
        }
        for stage in 0..5 {
            let mut c = Config::default();
            c.dpi[stage] = dpi;
            c.stage = stage;
            c.validate().unwrap();
            let b = c.dpi_report();
            assert_eq!(b[8 + stage], code);
            assert_eq!(b[24], (stage + 1) as u8);
            assert_eq!(b[6], 0x20 | if dpi > 12000 { 1 << stage } else { 0 });
            assert_eq!(b[6], b[7]);
            assert_eq!(
                b[16 + stage],
                ((10100..=12000).contains(&dpi) || (20100..=22000).contains(&dpi)) as u8
            );
            let checksum = u16::from_be_bytes([b[50], b[51]]);
            assert_eq!(checksum, b[3..50].iter().map(|v| *v as u16).sum::<u16>());
        }
    }
    for &(dpi, code) in &[(1200, 0x1c), (6400, 0x96), (6450, 0x97), (22000, 0x81)] {
        assert!(DPI_TABLE.contains(&(dpi, code)));
    }
}
#[test]
fn every_battery_value_and_state_is_bounded() {
    for prefix in [0x10, 0x55] {
        for state in 0..=255u8 {
            for raw in 0..=255u8 {
                let result = parse(&[3, prefix, 0x40, state, raw]);
                let max = if prefix == 0x10 { 10 } else { 100 };
                if (1..=3).contains(&state) && raw <= max {
                    match result {
                        Some(Input::Battery(p, s)) => {
                            assert_eq!(s, state);
                            assert_eq!(p, if prefix == 0x10 { raw * 10 } else { raw });
                        }
                        _ => panic!("Missing valid battery record"),
                    }
                } else {
                    assert!(result.is_none());
                }
            }
        }
    }
}
#[test]
fn ack_stage_and_truncated_reports() {
    for prefix in [0x10, 0x55] {
        for report in [4, 5, 6, 8] {
            for status in 0..=255u8 {
                assert!(
                    matches!(parse(&[3,prefix,0x50,status,report]),Some(Input::Ack(id,ok)) if id==report && ok==(status==0))
                );
            }
        }
    }
    for prefix in [0, 0xa9, 0xff] {
        assert!(parse(&[3, prefix, 0x50, 0, 4]).is_none());
    }
    assert!(matches!(
        parse(&[3, 0x10, 0x50, 0, 4]),
        Some(Input::Ack(4, true))
    ));
    assert!(matches!(
        parse(&[3, 0x10, 0x50, 1, 5]),
        Some(Input::Ack(5, false))
    ));
    for stage in 0..=255u8 {
        for b in [vec![3, 0x10, 0x10, stage, 0], vec![3, 0x10, 0x10, 0, stage]] {
            if (1..=5).contains(&stage) {
                assert!(matches!(parse(&b),Some(Input::Stage(s)) if s==stage as usize-1));
            } else {
                assert!(parse(&b).is_none());
            }
        }
    }
    for len in 0..4 {
        assert!(parse(&[3, 0x10, 0x40, 1][..len]).is_none());
    }
    for seed in 0..256u16 {
        for len in 0..128 {
            let b: Vec<_> = (0..len)
                .map(|i| seed.wrapping_mul(17).wrapping_add(i as u16 * 23) as u8)
                .collect();
            let _ = parse(&b);
        }
    }
}
#[test]
fn lighting_power_packing_and_polling_values() {
    for mode in 0..7 {
        for deep in 1..=60 {
            for value in [1, 8] {
                let mut c = Config::default();
                c.mode = mode;
                c.deep_sleep = deep;
                c.speed = value;
                c.brightness = value;
                let b = c.lighting_report();
                assert_eq!(b[3], (mode as u8) * 16);
                assert_eq!(b[4] >> 4, (deep - 1) / 16);
                assert_eq!(b[4] & 15, value);
                assert_eq!(b[5] & 15, value);
                assert_eq!(b[5] >> 4, deep % 16);
                assert_eq!(
                    u16::from_be_bytes([b[11], b[12]]),
                    b[3..11].iter().map(|v| *v as u16).sum::<u16>()
                );
                if mode == 0 {
                    assert_eq!(&b[6..9], &[0, 0, 0]);
                }
            }
        }
    }
    for (hz, pair) in [
        (125, [8, 247]),
        (250, [4, 251]),
        (500, [2, 253]),
        (1000, [1, 254]),
    ] {
        let mut c = Config::default();
        c.polling = hz;
        assert_eq!(c.reports()[2][3..5], pair);
    }
    for ms in (4..=50).step_by(2) {
        let mut c = Config::default();
        c.debounce = ms;
        c.validate().unwrap();
        assert_eq!(c.lighting_report()[10], ms / 2);
    }
}
#[test]
fn invalid_configurations_are_rejected() {
    let mut c = Config::default();
    c.stage = 5;
    assert!(c.validate().is_err());
    c.stage = 0;
    c.mode = 7;
    assert!(c.validate().is_err());
    c.mode = 1;
    for dpi in [0, 49, 51, 10050, 22001, u16::MAX] {
        c.dpi[0] = dpi;
        assert!(c.validate().is_err());
    }
    c.dpi[0] = 400;
    for ms in [0, 3, 5, 51, 255] {
        c.debounce = ms;
        assert!(c.validate().is_err());
    }
    c.debounce = 8;
    c.polling = 2000;
    assert!(c.validate().is_err());
    c.polling = 1000;
    c.sleep = 0;
    assert!(c.validate().is_err());
    c.sleep = 31;
    assert!(c.validate().is_err());
    c.sleep = 5;
    c.deep_sleep = 61;
    assert!(c.validate().is_err());
}
#[test]
fn profile_presets_and_names() {
    for name in profiles::PRESETS {
        profiles::preset(name).unwrap().validate().unwrap();
        assert!(profiles::profile_name(name).is_err());
    }
    let c = profiles::preset("Balanced / Everyday").unwrap();
    assert_eq!(c.dpi, [400, 800, 1600, 2400, 3200]);
    assert_eq!(c.rgb, [0, 180, 255]);
    assert_eq!(c.polling, 500);
    assert!(c.ripple);
    for name in ["", "../bad", "a/b", "bad.json", "x\ny", "a:b"] {
        assert!(profiles::profile_name(name).is_err());
    }
    assert_eq!(profiles::profile_name("  Work  ").unwrap(), "Work");
}
#[test]
fn profile_atomic_roundtrip_and_corrupt_file_preservation() {
    let dir = std::env::temp_dir().join(format!(
        "openshark-store-test-{}-{}",
        std::process::id(),
        chrono::Utc::now().timestamp_nanos_opt().unwrap()
    ));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("settings.json");
    let mut s = Store::default();
    s.config.speed = 7;
    s.mouse_image = 2;
    s.config.brightness = 3;
    s.profiles.insert("Work".into(), s.config.clone());
    s.save_to(&path).unwrap();
    let loaded = Store::load_from(&path).unwrap();
    assert_eq!(loaded.config, s.config);
    assert_eq!(loaded.profiles, s.profiles);
    assert_eq!(loaded.mouse_image, 2);
    assert!(!path.with_extension("json.tmp").exists());
    s.config.mode = 4;
    s.save_to(&path).unwrap();
    assert_eq!(Store::load_from(&path).unwrap().config.mode, 4);
    let valid_file = std::fs::read(&path).unwrap();
    s.profiles.get_mut("Work").unwrap().stage = 99;
    assert!(s.save_to(&path).is_err());
    assert_eq!(std::fs::read(&path).unwrap(), valid_file);
    for content in [
        "broken json",
        r#"{"version":99}"#,
        r#"{"version":1,"config":{"stage":99}}"#,
    ] {
        std::fs::write(&path, content).unwrap();
        assert!(Store::load_from(&path).is_err());
        assert_eq!(std::fs::read_to_string(&path).unwrap(), content);
    }
    let mut legacy = serde_json::to_value(Store::default()).unwrap();
    legacy.as_object_mut().unwrap().remove("mouse_image");
    std::fs::write(&path, serde_json::to_vec(&legacy).unwrap()).unwrap();
    assert_eq!(Store::load_from(&path).unwrap().mouse_image, 0);
    legacy["mouse_image"] = serde_json::json!(1);
    std::fs::write(&path, serde_json::to_vec(&legacy).unwrap()).unwrap();
    assert_eq!(Store::load_from(&path).unwrap().mouse_image, 0);
    legacy["mouse_image"] = serde_json::json!(999);
    std::fs::write(&path, serde_json::to_vec(&legacy).unwrap()).unwrap();
    assert_eq!(Store::load_from(&path).unwrap().mouse_image, 0);
    std::fs::remove_file(path).unwrap();
    std::fs::remove_dir(dir).unwrap();
}

#[test]
fn tray_assets_render_at_battery_boundaries() {
    for battery in [
        None,
        Some(0),
        Some(19),
        Some(20),
        Some(24),
        Some(25),
        Some(50),
        Some(51),
        Some(100),
    ] {
        crate::icon::tray_icon(
            battery
                .map(crate::icon::TrayState::Level)
                .unwrap_or(crate::icon::TrayState::Unknown),
        )
        .unwrap();
    }
    crate::icon::tray_icon(crate::icon::TrayState::Charging).unwrap();
    crate::icon::tray_icon(crate::icon::TrayState::Disconnected).unwrap();
}
