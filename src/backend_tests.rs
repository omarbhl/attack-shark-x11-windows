//! Backend conformance against outputs executed from the pinned upstream builders.
use crate::protocol::{Config, Macro};
use serde::Deserialize;

#[derive(Deserialize)]
struct Case {
    label: String,
    config: Config,
    wireless: Vec<u8>,
    wired: Vec<u8>,
}
#[derive(Deserialize)]
struct MacroCase {
    r#macro: Macro,
    pages: Vec<Vec<u8>>,
    response: Vec<u8>,
}
#[derive(Deserialize)]
struct Reference {
    commit: String,
    cases: Vec<Case>,
    macros: Vec<MacroCase>,
}
fn reference() -> Reference {
    serde_json::from_str(include_str!("../tests/reference/haruka-247eda6.json")).unwrap()
}
fn actual(c: &Config, id: u8) -> Vec<u8> {
    if id == 12 {
        c.profile_report()
    } else {
        c.reports().into_iter().find(|p| p[0] == id).unwrap()
    }
}
fn conformance(id: u8) {
    let r = reference();
    assert_eq!(r.commit, "247eda6153bd517e953f7505a133d43f923fe32f");
    let mut count = 0;
    for case in r.cases.iter().filter(|c| c.wireless[0] == id) {
        case.config
            .validate()
            .unwrap_or_else(|e| panic!("{}: {e}", case.label));
        let packet = actual(&case.config, id);
        assert_eq!(packet, case.wireless, "{} wireless", case.label);
        // Upstream wired packets omit padding; Windows pads to descriptor capacity.
        assert_eq!(
            packet[..case.wired.len()],
            case.wired,
            "{} wired payload",
            case.label
        );
        // Upstream's 51-byte wired DPI slice drops checksum byte 51. Keep both
        // checksum bytes in Windows' descriptor-padded report; do not copy that truncation.
        let payload_end = if id == 4 { 52 } else { case.wired.len() };
        assert!(packet[payload_end..].iter().all(|b| *b == 0));
        count += 1;
    }
    assert!(count > 0);
}
#[test]
fn upstream_dpi_values_flags_stages_colors_and_tracking_match() {
    conformance(4)
}
#[test]
fn upstream_lighting_debounce_and_every_sleep_value_match() {
    conformance(5)
}
#[test]
fn upstream_polling_rates_in_every_profile_match() {
    conformance(6)
}
#[test]
fn upstream_every_button_action_in_every_slot_matches() {
    conformance(8)
}
#[test]
fn upstream_all_valid_profile_banks_and_counts_match() {
    conformance(12)
}
#[test]
fn upstream_macro_modes_delays_directions_and_page_boundaries_match() {
    let r = reference();
    assert_eq!(r.macros.len(), 78);
    for c in r.macros {
        assert_eq!(
            crate::settings_read::decode_macro(&c.response).unwrap(),
            c.r#macro
        );
        assert_eq!(c.r#macro.reports().unwrap(), c.pages, "{:?}", c.r#macro);
    }
}

#[test]
fn every_settings_checksum_failure_is_rejected_before_configuration_is_returned() {
    let c = Config::default();
    let p = [
        c.profile_report(),
        c.dpi_report(),
        c.lighting_report(),
        c.reports()[2].clone(),
        c.buttons_report(),
    ];
    for (slot, start, end) in [(0, 2, 5), (1, 3, 51), (2, 3, 12), (3, 3, 4), (4, 3, 58)] {
        for index in start..=end {
            let mut bad = p.clone();
            bad[slot][index] ^= 1;
            assert!(
                crate::settings_read::decode_settings(&bad[0], &bad[1], &bad[2], &bad[3], &bad[4])
                    .is_err(),
                "slot={slot} byte={index}"
            );
        }
    }
}

#[test]
fn macro_utf8_capacity_and_delay_limits_are_validated_without_truncation() {
    let mut m = Macro::default();
    m.name = "é".repeat(10);
    assert!(m.reports().is_ok());
    m.name.push('é');
    assert!(m.reports().is_err());
    m.name = "macro".into();
    m.actions = vec![
        crate::protocol::MacroAction {
            key: 4,
            release: false,
            delay: 1280
        };
        25
    ];
    assert!(m.reports().is_ok());
    m.actions.push(m.actions[0].clone());
    assert!(m.reports().is_err());
    m.actions.clear();
    m.loops = 0;
    assert!(m.reports().is_err());
}

#[test]
fn duplicate_macro_ids_are_rejected_instead_of_overwriting_each_other() {
    let mut c = Config::default();
    c.macros = vec![Macro::default(), Macro::default()];
    assert!(c.validate().is_err());
    c.macros[1].id = 2;
    assert!(c.validate().is_ok());
}

#[test]
fn legacy_speed_migration_does_not_accept_arbitrary_corrupt_values() {
    let dir = std::env::temp_dir().join(format!(
        "attackshark-x11-windows-speed-audit-{}",
        std::process::id()
    ));
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join("settings.json");
    for (speed, valid) in [(6, true), (8, true), (0, false), (9, false), (255, false)] {
        let mut s = crate::profiles::Store::default();
        s.config.speed = speed;
        std::fs::write(&file, serde_json::to_vec(&s).unwrap()).unwrap();
        let loaded = crate::profiles::Store::load_from(&file);
        assert_eq!(loaded.is_ok(), valid);
        if let Ok(s) = loaded {
            assert_eq!(s.config.speed, 5);
        }
    }
    std::fs::remove_file(file).unwrap();
    std::fs::remove_dir(dir).unwrap();
}
fn decode(c: &Config) -> anyhow::Result<Config> {
    let p = c.reports();
    crate::settings_read::decode_settings(&c.profile_report(), &p[0], &p[1], &p[2], &p[3])
}
#[test]
fn every_reference_setting_decodes_to_the_same_wire_configuration() {
    for case in reference().cases {
        let read = decode(&case.config).unwrap_or_else(|e| panic!("{}: {e}", case.label));
        // High DPI requests can quantize to identical firmware bytes: compare bytes, not labels.
        assert_eq!(read.reports(), case.config.reports(), "{}", case.label);
        assert_eq!(read.profile_report(), case.config.profile_report());
    }
}
#[test]
fn malformed_settings_never_panic_and_reject_overflowed_debounce() {
    let c = Config::default();
    let packets = [
        c.profile_report(),
        c.dpi_report(),
        c.lighting_report(),
        c.reports()[2].clone(),
        c.buttons_report(),
    ];
    let read =
        |p: &[Vec<u8>; 5]| crate::settings_read::decode_settings(&p[0], &p[1], &p[2], &p[3], &p[4]);
    for slot in 0..5 {
        for length in 0..packets[slot].len() {
            let mut p = packets.clone();
            p[slot].truncate(length);
            assert!(read(&p).is_err());
        }
    }
    for value in 0..=255u8 {
        let mut p = packets.clone();
        p[2][10] = value;
        let sum: u16 = p[2][3..=10].iter().map(|b| *b as u16).sum();
        p[2][11..13].copy_from_slice(&sum.to_be_bytes());
        let result = std::panic::catch_unwind(|| read(&p));
        assert!(result.is_ok(), "decoder panicked on debounce byte {value}");
        assert_eq!(result.unwrap().is_ok(), (2..=25).contains(&value));
    }
}
#[test]
fn readback_rejects_mixed_profile_reports_instead_of_combining_banks() {
    let c = Config::default();
    let mut p = c.reports();
    for slot in 0..4 {
        p[slot][2] = 2;
        assert!(
            crate::settings_read::decode_settings(&c.profile_report(), &p[0], &p[1], &p[2], &p[3])
                .is_err()
        );
        p[slot][2] = 1;
    }
}
#[test]
fn malformed_input_packets_are_ignored_for_every_event_and_parameter() {
    use crate::protocol::{Input, parse};
    for event in 0..=255u8 {
        for parameter in 0..=255u8 {
            let p = [3, 0x55, event, parameter, 4];
            let expected = match event {
                0x10 => (1..=8).contains(&parameter),
                0x40 | 0x41 => (1..=3).contains(&parameter),
                0x50 => parameter <= 1,
                0x80 => parameter < 5,
                _ => false,
            };
            assert_eq!(parse(&p).is_some(), expected);
        }
    }
    assert!(matches!(
        parse(&[3, 0x55, 0x50, 1, 6]),
        Some(Input::Ack(6, false))
    ));
    for length in 0..5 {
        assert!(parse(&[3, 0x55, 0x50, 0, 4][..length]).is_none());
    }
}
#[test]
fn independent_setting_edits_send_only_their_own_report() {
    let baseline = Config::default();
    let edits: [(u8, fn(&mut Config)); 13] = [
        (4, |c| c.dpi[0] = 400),
        (4, |c| c.stage = 2),
        (4, |c| c.indicator = 1),
        (4, |c| c.angle_snap = true),
        (4, |c| c.ripple = false),
        (4, |c| c.stage_colors[7] = [1, 2, 3]),
        (5, |c| c.debounce = 4),
        (5, |c| c.sleep = 30.),
        (5, |c| c.deep_sleep = 60),
        (5, |c| c.mode = 6),
        (5, |c| c.rgb = [0, 0, 0]),
        (6, |c| c.polling = 125),
        (8, |c| c.buttons[17] = [17, 3, 4]),
    ];
    for (id, edit) in edits {
        let mut c = baseline.clone();
        edit(&mut c);
        c.validate().unwrap();
        assert_eq!(
            c.changes(&baseline)
                .iter()
                .map(|p| p[0])
                .collect::<Vec<_>>(),
            vec![id]
        );
    }
    assert!(baseline.changes(&baseline).is_empty());
}
