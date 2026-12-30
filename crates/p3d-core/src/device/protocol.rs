//! Decoder for the PULSE 3D adapter (054C:0D5E) status report 0xB0.
//!
//! The layout comes from community passive captures (medinpiranej/headset-stats,
//! Matheus-Gomez/pulse3d-control, Ashraf-Obay/pulse3d-battery). It is input only:
//! this application never writes an output or feature report to the device.
use serde::{Deserialize, Serialize};

pub const VENDOR_ID: u16 = 0x054C;
pub const PRODUCT_ID: u16 = 0x0D5E;
pub const STATUS_USAGE_PAGE: u16 = 0xFF01;
pub const STATUS_USAGE: u16 = 0x0020;
pub const REPORT_ID: u8 = 0xB0;
pub const BALANCE_CENTRE: u8 = 40;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Event {
    VolumeUp,
    VolumeDown,
    GameButton,
    ChatButton,
    MuteButton,
    BatteryUpdate,
    PowerChanging,
    LinkUp,
    PowerOff,
    Unknown(u8),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Status {
    pub headset_on: bool,
    pub mic_muted: bool,
    /// Percent in steps of 10. `None` while charging (the adapter reports no level).
    pub battery: Option<u8>,
    pub charging: bool,
    /// 40 is centred; lower favours game, higher favours chat.
    pub balance: u8,
    pub volume: u8,
    pub event: Event,
}

pub fn parse(r: &[u8]) -> Option<Status> {
    if r.len() < 8 || r[0] != REPORT_ID || r[6] != 0x11 {
        return None;
    }
    let charging = r[3] == 0x80;
    if (!charging && r[3] > 100) || r[2] > 100 || r[7] > 100 {
        return None;
    }
    let event = match r[5] {
        0x11 => Event::VolumeUp,
        0x12 => Event::VolumeDown,
        0x13 => Event::GameButton,
        0x14 => Event::ChatButton,
        0x15 => Event::MuteButton,
        0x58 => Event::BatteryUpdate,
        0x59 => Event::PowerChanging,
        0x5A => Event::LinkUp,
        0x5B => Event::PowerOff,
        other => Event::Unknown(other),
    };
    Some(Status {
        headset_on: r[4] & 0x04 != 0,
        mic_muted: r[4] & 0x02 == 0,
        battery: (!charging).then_some(r[3]),
        charging,
        balance: r[2],
        volume: r[7],
        event,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    fn hex(s: &str) -> Vec<u8> {
        s.split(' ').map(|b| u8::from_str_radix(b, 16).unwrap()).collect()
    }
    // Frames below are published hardware captures.
    #[test]
    fn mute_frame() {
        let s = parse(&hex("B0 05 28 32 ED 15 11 64")).unwrap();
        assert!(s.headset_on && s.mic_muted);
        assert_eq!(
            (s.battery, s.volume, s.balance, s.event),
            (Some(50), 100, 40, Event::MuteButton)
        );
    }
    #[test]
    fn chat_and_game_buttons() {
        let c = parse(&hex("B0 05 1E 32 EF 14 11 64")).unwrap();
        assert_eq!((c.balance, c.event), (30, Event::ChatButton));
        let g = parse(&hex("B0 05 14 32 EF 13 11 64")).unwrap();
        assert_eq!((g.balance, g.event), (20, Event::GameButton));
    }
    #[test]
    fn charging_has_no_level() {
        let s = parse(&hex("B0 02 28 80 EF 58 11 28")).unwrap();
        assert!(s.charging);
        assert_eq!(s.battery, None);
    }
    #[test]
    fn powered_off() {
        assert!(!parse(&hex("B0 02 28 32 E3 5B 11 28")).unwrap().headset_on);
    }
    #[test]
    fn rejects_garbage() {
        assert!(parse(&[0xB0, 1, 2]).is_none());
        assert!(parse(&hex("B1 05 28 32 EF 11 11 64")).is_none());
        assert!(parse(&hex("B0 05 28 F0 EF 11 11 64")).is_none());
    }
}
