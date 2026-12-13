use super::*;
use std::{cell::RefCell, collections::VecDeque};
enum Step {
    Send(Vec<u8>),
    Get(u8, Vec<u8>),
    Pause,
    Error,
}
struct Script {
    steps: RefCell<VecDeque<Step>>,
    short: bool,
}
impl Script {
    fn new(steps: Vec<Step>) -> Self {
        Self {
            steps: RefCell::new(steps.into()),
            short: false,
        }
    }
    fn done(&self) {
        assert!(self.steps.borrow().is_empty());
    }
}
impl FeatureIo for Script {
    fn send(&self, b: &[u8]) -> Result<()> {
        match self
            .steps
            .borrow_mut()
            .pop_front()
            .expect("unexpected send")
        {
            Step::Send(expected) => assert_eq!(b, expected),
            Step::Error => anyhow::bail!("simulated transport failure"),
            _ => panic!("read sequence out of order"),
        }
        ensure!(!self.short, "simulated short write error");
        Ok(())
    }
    fn get(&self, b: &mut [u8]) -> Result<usize> {
        match self.steps.borrow_mut().pop_front().expect("unexpected get") {
            Step::Get(id, response) => {
                assert_eq!(b[0], id);
                assert_eq!(
                    b.len(),
                    match id {
                        0xa0 => 8,
                        4 => 56,
                        5 => 15,
                        6 => 9,
                        8 => 59,
                        9 => 131,
                        12 => 10,
                        _ => panic!("unexpected report"),
                    },
                    "GET_REPORT must use Haruka's logical length, not descriptor maximum"
                );
                assert!(b[1..].iter().all(|v| *v == 0));
                b[..response.len()].copy_from_slice(&response);
                Ok(response.len())
            }
            Step::Error => anyhow::bail!("simulated transport failure"),
            _ => panic!("authorization must precede each read"),
        }
    }
    fn pause(&self, d: Duration) {
        assert_eq!(d, Duration::from_millis(250));
        assert!(matches!(
            self.steps.borrow_mut().pop_front(),
            Some(Step::Pause)
        ));
    }
}
#[test]
fn angle_toggle_preserves_tracking_flags_and_matches_only_correct_readback() {
    for on in [true, false] {
        for ripple in [true, false] {
            let original = Config {
                angle_snap: !on,
                ripple,
                tracking_flags: [0x20, 0x10],
                ..Default::default()
            };
            let mut responses = vec![];
            authorize(&mut responses, 12, 0, original.profile_report());
            for id in [4, 5, 6, 8] {
                let report = original.reports().into_iter().find(|r| r[0] == id).unwrap();
                authorize(&mut responses, id, original.profile, report);
            }
            let mut observed = read(&Script::new(responses), 134).unwrap();
            assert_eq!(observed.angle_snap, !on);
            observed.angle_snap = on;
            let expected = observed.dpi_report();
            assert_eq!(expected[3], 0x20 | on as u8);
            assert_eq!(expected[4], 0x10 | ripple as u8);
            assert_eq!(&expected[4..50], &original.dpi_report()[4..50]);
            for (report, matched) in [(original.dpi_report(), false), (expected.clone(), true)] {
                let mut steps = vec![];
                authorize(&mut steps, 12, 0, original.profile_report());
                authorize(&mut steps, 4, original.profile, report);
                assert_eq!(
                    matches_setting(&Script::new(steps), 134, &expected).unwrap(),
                    matched
                );
            }
        }
    }
}
#[test]
fn readback_verification_requires_matching_profile_values_and_valid_checksums() {
    let config = Config::default();
    for expected in config
        .reports()
        .into_iter()
        .filter(|p| [4, 5, 6, 8].contains(&p[0]))
    {
        for scenario in 0..4 {
            let mut observed = config.clone();
            if scenario == 1 {
                observed.polling = 125;
                observed.dpi[0] = 400;
                observed.brightness = 1;
                observed.buttons[7] = [8, 0, 0];
            }
            if scenario == 2 {
                observed.profile = 2;
                observed.profile_count = 2;
            }
            let mut steps = vec![];
            authorize(&mut steps, 12, 0, observed.profile_report());
            if scenario != 2 {
                let mut report = observed
                    .reports()
                    .into_iter()
                    .find(|r| r[0] == expected[0])
                    .unwrap();
                if scenario == 3 {
                    report[3] ^= 1;
                }
                authorize(&mut steps, report[0], observed.profile, report);
            }
            let script = Script::new(steps);
            let result = matches_setting(&script, 134, &expected);
            if scenario == 2 {
                assert!(result.unwrap_err().is::<WrongSlot>());
            } else if scenario == 3 {
                assert!(result.is_err());
            } else {
                assert_eq!(result.unwrap(), scenario == 0);
            }
            script.done();
        }
    }
}

#[test]
fn targeted_verification_rejects_bad_metadata_mixed_profiles_and_invalid_requests() {
    let config = Config::default();
    let expected = config.reports()[2].clone();
    for scenario in 0..3 {
        let mut profile = config.profile_report();
        if scenario == 0 {
            profile[3] ^= 1;
        }
        if scenario == 1 {
            profile[2] = 0;
            profile[3] = 255;
        }
        let mut steps = vec![];
        authorize(&mut steps, 12, 0, profile);
        if scenario == 2 {
            let mut other_bank = expected.clone();
            other_bank[2] = 2;
            authorize(&mut steps, 6, 1, other_bank);
        }
        let script = Script::new(steps);
        assert!(matches_setting(&script, 134, &expected).is_err());
        script.done();
    }
    for invalid in [vec![], vec![6, 9], vec![0x10, 2], {
        let mut r = expected.clone();
        r[2] = 0;
        r
    }] {
        let script = Script::new(vec![]);
        assert!(matches_setting(&script, 134, &invalid).is_err());
        script.done();
    }
}

#[test]
fn factory_slot_two_with_mirrored_multiplier_masks() {
    // X11 receiver, 2026-12-12. Only the five feature payloads are needed.
    let mut steps = vec![];
    authorize(&mut steps, 12, 0, vec![12, 10, 2, 253, 5, 250, 0, 0, 0, 0]);
    authorize(
        &mut steps,
        4,
        2,
        vec![
            4, 56, 2, 0, 1, 63, 32, 32, 18, 37, 56, 75, 117, 129, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 2,
            255, 0, 0, 0, 255, 0, 0, 0, 255, 255, 255, 0, 0, 255, 255, 255, 0, 255, 255, 64, 0,
            255, 255, 255, 2, 15, 104, 0, 0, 0, 0,
        ],
    );
    authorize(
        &mut steps,
        5,
        2,
        vec![5, 15, 2, 0, 3, 168, 0, 255, 0, 1, 4, 1, 175, 0, 0],
    );
    authorize(&mut steps, 6, 2, vec![6, 9, 2, 1, 254, 0, 0, 0, 0]);
    authorize(
        &mut steps,
        8,
        2,
        vec![
            8, 59, 2, 2, 0, 0, 3, 0, 0, 4, 0, 0, 0, 0, 0, 0, 0, 0, 13, 0, 0, 6, 0, 0, 5, 0, 0, 0,
            0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 9, 0, 0, 10, 0, 0,
            0, 52,
        ],
    );
    let script = Script::new(steps);
    let c = read(&script, 134).unwrap();
    script.done();
    assert_eq!(
        (c.profile, c.profile_count, c.stage, c.polling),
        (2, 5, 1, 1000)
    );
    assert_eq!(c.dpi, [800, 1600, 2400, 3200, 5000, 22000, 0, 0]);
    assert_eq!(&c.dpi_report()[6..8], &[32, 0]);
    let mut mirrored = c.dpi_report();
    mirrored[7] = 32;
    mirrored[51] += 32;
    let mut steps = vec![];
    authorize(&mut steps, 12, 0, c.profile_report());
    authorize(&mut steps, 4, 2, mirrored);
    assert!(matches_setting(&Script::new(steps), 134, &c.dpi_report()).unwrap());
}

#[test]
fn transport_failure_at_each_read_phase_stops_the_sequence() {
    for steps in [
        vec![Step::Error],
        vec![
            Step::Send(permission(134, 4, 56, 1)),
            Step::Pause,
            Step::Error,
        ],
        vec![
            Step::Send(permission(134, 4, 56, 1)),
            Step::Pause,
            Step::Get(0xa0, vec![0xa0, 1]),
            Step::Error,
        ],
    ] {
        let script = Script::new(steps);
        assert!(get(&script, 134, 4, 56, 1).is_err());
        script.done();
    }
}
fn permission(capacity: usize, id: u8, len: u8, parameter: u8) -> Vec<u8> {
    let mut p = vec![0; capacity.max(8)];
    p[..8].copy_from_slice(&[0xa0, id, len, 0, parameter, 0, 0, 0]);
    p
}
fn authorize(steps: &mut Vec<Step>, id: u8, parameter: u8, response: Vec<u8>) {
    steps.extend([
        Step::Send(permission(134, id, response.len() as u8, parameter)),
        Step::Pause,
        Step::Get(0xa0, vec![0xa0, 1]),
        Step::Get(id, response),
    ]);
}
#[test]
fn each_settings_read_requires_fresh_authorization_and_correct_bank_parameter() {
    let mut config = Config::default();
    config.profile = 5;
    config.profile_count = 5;
    let mut steps = vec![];
    authorize(&mut steps, 12, 0, config.profile_report());
    for p in config.reports() {
        authorize(&mut steps, p[0], 5, p);
    }
    let script = Script::new(steps);
    let got = read(&script, 134).unwrap();
    assert_eq!(got.reports(), config.reports());
    assert_eq!(got.profile_report(), config.profile_report());
    script.done();
}
#[test]
fn denied_short_and_wrong_authorizations_never_issue_a_target_read() {
    for reply in [vec![], vec![0xa0], vec![0xa0, 2], vec![4, 1]] {
        let script = Script::new(vec![
            Step::Send(permission(134, 4, 56, 1)),
            Step::Pause,
            Step::Get(0xa0, reply),
        ]);
        assert!(get(&script, 134, 4, 56, 1).is_err());
        script.done();
    }
    let mut script = Script::new(vec![Step::Send(permission(134, 4, 56, 1))]);
    script.short = true;
    assert!(get(&script, 134, 4, 56, 1).is_err());
    script.done();
}
#[test]
fn pending_authorization_is_polled_without_resending_permission_or_reading_target_early() {
    let report = Config::default().dpi_report();
    let mut steps = vec![Step::Send(permission(134, 4, 56, 1))];
    for status in [0, 0, 1] {
        steps.extend([Step::Pause, Step::Get(0xa0, vec![0xa0, status])]);
    }
    steps.push(Step::Get(4, report.clone()));
    let script = Script::new(steps);
    assert_eq!(get(&script, 134, 4, 56, 1).unwrap(), report);
    script.done();
}
#[test]
fn unavailable_authorization_stops_after_eight_checks_without_target_access() {
    let mut steps = vec![Step::Send(permission(134, 4, 56, 1))];
    for _ in 0..8 {
        steps.extend([Step::Pause, Step::Get(0xa0, vec![0xa0, 0])]);
    }
    let script = Script::new(steps);
    assert!(
        get(&script, 134, 4, 56, 1)
            .unwrap_err()
            .to_string()
            .contains("asleep or busy")
    );
    script.done();
}
#[test]
fn truncated_and_wrong_target_responses_are_rejected() {
    for response in [vec![], vec![4; 55], vec![5; 56]] {
        let script = Script::new(vec![
            Step::Send(permission(134, 4, 56, 1)),
            Step::Pause,
            Step::Get(0xa0, vec![0xa0, 1]),
            Step::Get(4, response),
        ]);
        assert!(get(&script, 134, 4, 56, 1).is_err());
        script.done();
    }
}
#[test]
fn unsupported_and_bootloader_reads_never_send_a_permission() {
    let script = Script::new(vec![]);
    for id in 0..=255u8 {
        if ![4, 5, 6, 8, 9, 12].contains(&id) {
            assert!(get(&script, 134, id, 10, 1).is_err());
        }
    }
    script.done();
}

#[test]
fn invalid_profile_metadata_stops_before_requesting_a_bank() {
    for (bank, count) in [(0u8, 1u8), (6, 6), (2, 1), (1, 255)] {
        let p = vec![12, 10, bank, !bank, count, !count, 0, 0, 0, 0];
        let mut steps = vec![];
        authorize(&mut steps, 12, 0, p);
        let script = Script::new(steps);
        assert!(read(&script, 134).is_err());
        script.done();
    }
}
#[test]
fn macro_read_uses_macro_id_parameter_and_little_endian_response_checksum() {
    let mut p = vec![0; 131];
    p[..8].copy_from_slice(&[9, 131, 255, 2, 12, 34, 56, 3]);
    p[8..12].copy_from_slice(b"Test");
    p[28] = 1;
    p[29] = 0x80 | 10;
    p[30] = 0xf1;
    let sum: u16 = p[3..129].iter().map(|v| *v as u16).sum();
    p[129..131].copy_from_slice(&sum.to_le_bytes());
    let mut steps = vec![];
    authorize(&mut steps, 9, 255, p.clone());
    let script = Script::new(steps);
    let got = read_macro(&script, 134, 255).unwrap();
    script.done();
    assert_eq!(got.id, 255);
    assert_eq!(got.actions[0].delay, 100);
    assert!(got.actions[0].release);
    for length in 0..131 {
        assert!(decode_macro(&p[..length]).is_err());
    }
    for index in 3..131 {
        let mut damaged = p.clone();
        damaged[index] ^= 1;
        assert!(decode_macro(&damaged).is_err());
    }
}

#[test]
fn macro_read_rejects_a_valid_response_for_another_id() {
    let mut response = vec![0; 131];
    response[..8].copy_from_slice(&[9, 131, 8, 0, 0, 0, 0, 1]);
    let checksum: u16 = response[3..129].iter().map(|v| *v as u16).sum();
    response[129..].copy_from_slice(&checksum.to_le_bytes());
    let mut steps = vec![];
    authorize(&mut steps, 9, 7, response);
    let script = Script::new(steps);
    assert!(
        read_macro(&script, 134, 7)
            .unwrap_err()
            .to_string()
            .contains("different ID")
    );
    script.done();
}
