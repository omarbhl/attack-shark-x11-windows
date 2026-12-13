//! Authorized feature reads, based only on the pinned Haruka driver.
use crate::protocol::{Config, Macro, MacroAction};
use anyhow::{Context, Result, ensure};
use hidapi::HidDevice;
use std::{thread, time::Duration};

// Keep the authorization/read sequence identical for real HID and scripted tests.
pub(crate) trait FeatureIo {
    fn send(&self, bytes: &[u8]) -> Result<()>;
    fn get(&self, bytes: &mut [u8]) -> Result<usize>;
    fn pause(&self, duration: Duration) {
        thread::sleep(duration);
    }
}
impl FeatureIo for HidDevice {
    fn send(&self, bytes: &[u8]) -> Result<()> {
        Ok(self.send_feature_report(bytes)?)
    }
    fn get(&self, bytes: &mut [u8]) -> Result<usize> {
        Ok(self.get_feature_report(bytes)?)
    }
}
fn get(
    device: &impl FeatureIo,
    capacity: usize,
    id: u8,
    length: usize,
    parameter: u8,
) -> Result<Vec<u8>> {
    ensure!([4, 5, 6, 8, 9, 12].contains(&id), "Unsupported read report");
    let mut permission = vec![0; capacity.max(8)];
    permission[..8].copy_from_slice(&[0xa0, id, length as u8, 0, parameter, 0, 0, 0]);
    crate::diagnostics::packet("READ_PERMISSION_TX", &permission);
    device
        .send(&permission)
        .with_context(|| format!("SET_REPORT authorization for 0x{id:02X}"))?;
    // GET_REPORT uses the report's logical length, as Haruka does, not the collection maximum.
    let mut authorization = vec![0; 8];
    let mut granted = false;
    // A0 00 means access is unavailable, not a malformed reply. Poll only A0, never the target.
    for check in 1..=8 {
        device.pause(Duration::from_millis(250));
        authorization.fill(0);
        authorization[0] = 0xa0;
        let size = device
            .get(&mut authorization)
            .with_context(|| format!("GET_REPORT authorization 0xA0 length=8 for 0x{id:02X}"))?;
        crate::diagnostics::packet(
            "READ_PERMISSION_RX",
            &authorization[..size.min(authorization.len())],
        );
        ensure!(
            size >= 2 && authorization[0] == 0xa0 && authorization[1] <= 1,
            "Malformed read authorization response"
        );
        if authorization[1] == 1 {
            granted = true;
            break;
        }
        crate::diagnostics::event(
            "READ_PERMISSION_WAIT",
            format!("target={id:02X} check={check}/8 access not available"),
        );
    }
    ensure!(
        granted,
        "Read permission was not granted; mouse may be asleep or busy. Move or click the mouse, then retry reading settings"
    );
    let mut bytes = vec![0; length];
    bytes[0] = id;
    let size = device
        .get(&mut bytes)
        .with_context(|| format!("GET_REPORT 0x{id:02X} length={length} parameter={parameter}"))?;
    crate::diagnostics::packet("FEATURE_RX", &bytes[..size.min(bytes.len())]);
    ensure!(
        size >= length && bytes[0] == id,
        "Short or mismatched feature read: target=0x{id:02X} expected={length} got={size} returned_id=0x{:02X}",
        bytes[0]
    );
    bytes.truncate(length);
    Ok(bytes)
}
fn sum(bytes: &[u8], start: usize, end: usize, index: usize) -> Result<()> {
    let sum: u16 = bytes[start..=end].iter().map(|v| *v as u16).sum();
    ensure!(
        sum == u16::from_be_bytes([bytes[index], bytes[index + 1]]),
        "Settings checksum mismatch"
    );
    Ok(())
}
#[derive(Debug)]
pub(crate) struct InvalidSettings;
impl std::fmt::Display for InvalidSettings {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Invalid mouse settings")
    }
}
#[derive(Debug)]
pub(crate) struct WrongSlot(pub u8, pub u8);
impl std::fmt::Display for WrongSlot {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "Mouse is on slot {}, expected {}. Read mouse settings before editing",
            self.0, self.1
        )
    }
}
impl std::error::Error for WrongSlot {}

pub(crate) fn profile_header(device: &impl FeatureIo, capacity: usize) -> Result<Vec<u8>> {
    let p = get(device, capacity, 12, 10, 0)?;
    ensure!(p[2] == !p[3] && p[4] == !p[5], "Profile checksum mismatch");
    ensure!(
        (1..=5).contains(&p[2]) && p[2] <= p[4] && p[4] <= 5,
        "Invalid device profile range"
    );
    Ok(p)
}
pub fn read(device: &impl FeatureIo, capacity: usize) -> Result<Config> {
    let p = profile_header(device, capacity)?;
    let d = get(device, capacity, 4, 56, p[2])?;
    let l = get(device, capacity, 5, 15, p[2])?;
    let r = get(device, capacity, 6, 9, p[2])?;
    let b = get(device, capacity, 8, 59, p[2])?;
    decode_settings(&p, &d, &l, &r, &b).context(InvalidSettings)
}
pub(crate) fn matches_setting(
    device: &impl FeatureIo,
    capacity: usize,
    expected: &[u8],
) -> Result<bool> {
    ensure!(
        matches!(expected.first(), Some(4 | 5 | 6 | 8)),
        "Unsupported verification report"
    );
    let length = match expected[0] {
        4 => 56,
        5 => 15,
        6 => 9,
        8 => 59,
        _ => unreachable!(),
    };
    ensure!(
        expected.len() == length && expected[1] as usize == length,
        "Invalid verification report length"
    );
    ensure!(
        (1..=5).contains(&expected[2]),
        "Invalid verification profile"
    );
    let profile = profile_header(device, capacity)?;
    if profile[2] != expected[2] {
        return Err(WrongSlot(profile[2], expected[2]).into());
    }
    let observed = get(device, capacity, expected[0], length, profile[2])?;
    if observed[2] != profile[2] {
        return Err(WrongSlot(observed[2], profile[2]).into());
    }
    match expected[0] {
        4 => {
            sum(&observed, 3, 49, 50)?;
            if observed[7] != expected[7] && observed[7] & !observed[6] == expected[7] {
                // A factory bank may echo the X double bits in Y. Only those
                // redundant bits and the corresponding checksum may differ.
                sum(expected, 3, 49, 50)?;
                return Ok(observed[..7] == expected[..7]
                    && observed[8..50] == expected[8..50]
                    && observed[52..] == expected[52..]);
            }
        }
        5 => sum(&observed, 3, 10, 11)?,
        6 => ensure!(observed[3] == !observed[4], "Polling checksum mismatch"),
        8 => sum(&observed, 3, 56, 57)?,
        _ => unreachable!(),
    }
    // Equality with the validated outgoing report checks every requested byte, not just the value.
    Ok(observed == expected)
}
pub(crate) fn decode_settings(p: &[u8], d: &[u8], l: &[u8], r: &[u8], b: &[u8]) -> Result<Config> {
    for (bytes, id, length) in [(p, 12, 10), (d, 4, 56), (l, 5, 15), (r, 6, 9), (b, 8, 59)] {
        ensure!(
            bytes.len() >= length && bytes[0] == id,
            "Short or mismatched settings report"
        );
    }
    ensure!(p[2] == !p[3] && p[4] == !p[5], "Profile checksum mismatch");
    let mut config = Config::default();
    ensure!(
        [d[2], l[2], r[2], b[2]].iter().all(|id| *id == p[2]),
        "Settings reports belong to different profiles"
    );
    config.profile = p[2];
    config.profile_count = p[4];
    sum(&d, 3, 49, 50)?;
    config.active_stages = d[5];
    config.stage = d[24]
        .checked_sub(1)
        .ok_or_else(|| anyhow::anyhow!("Invalid active stage"))? as usize;
    config.angle_snap = d[3] & 15 == 1;
    config.tracking_flags = [d[3] & 0xf0, d[4] & 0xf0];
    config.ripple = d[4] & 15 == 1;
    config.indicator = d[49];
    for i in 0..8 {
        let value = crate::protocol::decode_dpi(
            d[8 + i],
            d[16 + i],
            d[6] & (1 << i) != 0,
            d[7] & (1 << i) != 0,
        );
        if let Some(value) = value {
            config.dpi[i] = value;
        } else {
            ensure!(
                d[5] & (1 << i) == 0 && d[8 + i] == 0 && d[16 + i] == 0,
                "Unknown DPI encoding in slot {}, stage {} ({:02X}/{:02X}, masks {:02X}/{:02X})",
                p[2],
                i + 1,
                d[8 + i],
                d[16 + i],
                d[6],
                d[7]
            );
            config.dpi[i] = 0;
        }
        config.stage_colors[i].copy_from_slice(&d[25 + i * 3..28 + i * 3]);
    }
    sum(&l, 3, 10, 11)?;
    config.mode = (l[3] >> 4) as usize;
    config.speed = l[4] & 15;
    config.deep_sleep = (l[4] & 0xf0) | (l[5] >> 4);
    config.brightness = l[5] & 15;
    config.rgb.copy_from_slice(&l[6..9]);
    config.sleep = l[9] as f32 / 2.;
    config.debounce = l[10]
        .checked_mul(2)
        .ok_or_else(|| anyhow::anyhow!("Invalid debounce encoding"))?;
    ensure!(r[3] == !r[4], "Polling checksum mismatch");
    config.polling = match r[3] {
        1 => 1000,
        2 => 500,
        4 => 250,
        8 => 125,
        _ => anyhow::bail!("Unknown polling value"),
    };
    sum(&b, 3, 56, 57)?;
    for i in 0..18 {
        config.buttons[i].copy_from_slice(&b[3 + i * 3..6 + i * 3]);
    }
    config.validate()?;
    Ok(config)
}
pub fn read_macro(device: &impl FeatureIo, capacity: usize, id: u8) -> Result<Macro> {
    let b = get(device, capacity, 9, 131, id)?;
    let value = decode_macro(&b)?;
    ensure!(value.id == id, "Macro readback returned a different ID");
    Ok(value)
}
pub(crate) fn decode_macro(b: &[u8]) -> Result<Macro> {
    ensure!(
        b.len() >= 131 && b[0] == 9,
        "Short or mismatched macro report"
    );
    ensure!(
        !b[3..131].iter().all(|&byte| byte == 0xff),
        "Macro slot {} returned only FF bytes · no readable sequence",
        b[2]
    );
    let checksum: u16 = b[3..129].iter().map(|v| *v as u16).sum();
    ensure!(
        checksum == u16::from_le_bytes([b[129], b[130]]),
        "Macro checksum mismatch"
    );
    ensure!(
        b[28] <= 50,
        "Macro action count exceeds the 100-byte payload"
    );
    let name_bytes = &b[8..28];
    let end = name_bytes
        .iter()
        .position(|&byte| byte == 0)
        .unwrap_or(name_bytes.len());
    let name = std::str::from_utf8(&name_bytes[..end])?.to_owned();
    let mut m = Macro {
        id: b[2],
        name,
        mode: b[3],
        loops: b[7],
        rgb: [b[4], b[5], b[6]],
        actions: Vec::new(),
        ..Default::default()
    };
    let mut i = 29;
    while i + 1 < 129 {
        if b[i] == 0 && b[i + 1] == 0 {
            break;
        }
        let mut delay = (b[i] & 127) as u16 * 10;
        let extended = i + 3 < 129 && b[i + 3] == 3;
        if extended {
            delay += b[i + 2] as u16 * 200;
        }
        m.actions.push(MacroAction {
            release: b[i] & 128 != 0,
            key: b[i + 1],
            delay,
        });
        i += if extended { 4 } else { 2 };
    }
    m.reports()?;
    Ok(m)
}

#[cfg(test)]
#[path = "settings_read_tests.rs"]
mod tests;
