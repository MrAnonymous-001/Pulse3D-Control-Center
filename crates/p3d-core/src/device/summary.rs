//! Plain-language headset status. Never shows a number the adapter didn't send.
use crate::{
    mixer,
    protocol::{Event, Status},
};
use serde::Serialize;

const DASH: &str = "—";

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Summary {
    pub title: String,
    pub sub: String,
    pub battery: String,
    pub battery_note: String,
}

#[derive(Debug, Clone, Copy)]
pub struct Reading {
    pub status: Status,
    /// Unix seconds.
    pub at: u64,
}

#[derive(Debug, Clone, Copy, Default)]
pub struct Observed {
    /// The USB adapter is plugged in.
    pub dongle: bool,
    /// Report received since the adapter was last plugged in.
    pub live: Option<Reading>,
    /// Saved from an earlier session.
    pub last: Option<Reading>,
    pub battery_settling: bool,
}

pub fn ago(at: u64, now: u64) -> String {
    match now.saturating_sub(at) / 60 {
        0 => "just now".into(),
        m @ 1..=59 => format!("{m} min ago"),
        m @ 60..=1439 => format!("{} h ago", m / 60),
        m => format!("{} d ago", m / 1440),
    }
}

fn summary(title: &str, sub: impl Into<String>, battery: impl Into<String>, note: impl Into<String>) -> Summary {
    Summary {
        title: title.into(),
        sub: sub.into(),
        battery: battery.into(),
        battery_note: note.into(),
    }
}

pub fn headset(seen: Observed, now: u64) -> Summary {
    if !seen.dongle {
        return summary(
            "USB adapter not found",
            "Plug in the PULSE 3D wireless adapter",
            DASH,
            "No device",
        );
    }
    let Some(reading) = seen.live.or(seen.last) else {
        return summary(
            "Adapter connected",
            "Press a volume button on the headset to get its first status report",
            DASH,
            "Not reported yet",
        );
    };
    let st = reading.status;
    let battery = match (st.charging, st.battery) {
        (true, _) => "⚡".to_string(),
        (false, Some(b)) => format!("{b}%"),
        (false, None) => DASH.to_string(),
    };
    let note = if st.charging {
        "Charging (level not reported)".to_string()
    } else if seen.live.is_some() && seen.battery_settling {
        "May read high after charging; power-cycle to refresh".to_string()
    } else if seen.live.is_some() {
        "Reported in steps of 10%".to_string()
    } else {
        format!("Last seen {}", ago(reading.at, now))
    };
    if seen.live.is_none() {
        summary(
            "Adapter connected",
            "Waiting for a new report; press a volume button",
            battery,
            note,
        )
    } else if st.headset_on {
        let sub = format!("Updated {}", ago(reading.at, now));
        summary("Headset connected", sub, battery, note)
    } else {
        let sub = format!("Updated {}", ago(reading.at, now));
        summary("Headset is off", sub, DASH, "Headset off")
    }
}

/// On-screen banner for a headset button or power change. Volume presses stay quiet.
pub fn banner(status: Status, balance: u8) -> Option<(&'static str, String)> {
    let (game, chat) = mixer::gains(balance);
    let mix = || format!("Game {:.0}%  ·  Chat {:.0}%", game * 100.0, chat * 100.0);
    Some(match status.event {
        Event::GameButton => ("GAME", mix()),
        Event::ChatButton => ("CHAT", mix()),
        Event::MuteButton => ("MICROPHONE", if status.mic_muted { "Muted" } else { "Live" }.into()),
        Event::LinkUp => ("HEADSET", "Connected".into()),
        Event::PowerOff => ("HEADSET", "Powered off".into()),
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::protocol::parse;

    fn reading(frame: [u8; 8]) -> Reading {
        Reading {
            status: parse(&frame).unwrap(),
            at: 1000,
        }
    }

    const ON: [u8; 8] = [0xB0, 5, 0x28, 0x32, 0xEF, 0x11, 0x11, 0x64];
    const CHARGING: [u8; 8] = [0xB0, 2, 0x28, 0x80, 0xEF, 0x58, 0x11, 0x28];
    const OFF: [u8; 8] = [0xB0, 2, 0x28, 0x32, 0xE3, 0x5B, 0x11, 0x28];

    #[test]
    fn ages_read_naturally() {
        assert_eq!(ago(100, 130), "just now");
        assert_eq!(ago(0, 5 * 60), "5 min ago");
        assert_eq!(ago(0, 3 * 3600), "3 h ago");
        assert_eq!(ago(0, 2 * 86_400), "2 d ago");
        assert_eq!(ago(500, 0), "just now", "a clock that moved back is not an error");
    }

    #[test]
    fn no_adapter_shows_no_numbers() {
        let s = headset(
            Observed {
                last: Some(reading(ON)),
                ..Default::default()
            },
            2000,
        );
        assert_eq!((s.title.as_str(), s.battery.as_str()), ("USB adapter not found", DASH));
    }

    #[test]
    fn live_reading() {
        let r = reading(ON);
        let s = headset(
            Observed {
                dongle: true,
                live: Some(r),
                last: Some(r),
                battery_settling: false,
            },
            1000,
        );
        assert_eq!((s.title.as_str(), s.battery.as_str()), ("Headset connected", "50%"));
        assert_eq!(s.sub, "Updated just now");
    }

    #[test]
    fn old_reading_says_so() {
        let s = headset(
            Observed {
                dongle: true,
                last: Some(reading(ON)),
                ..Default::default()
            },
            1000 + 600,
        );
        assert_eq!(s.battery_note, "Last seen 10 min ago");
        assert!(s.sub.starts_with("Waiting"));
    }

    #[test]
    fn charging_settling_and_off() {
        let live = |frame, settling| {
            headset(
                Observed {
                    dongle: true,
                    live: Some(reading(frame)),
                    last: None,
                    battery_settling: settling,
                },
                1000,
            )
        };
        assert_eq!(live(CHARGING, false).battery, "⚡");
        assert!(live(ON, true).battery_note.starts_with("May read high"));
        let off = live(OFF, false);
        assert_eq!((off.title.as_str(), off.battery.as_str()), ("Headset is off", DASH));
    }

    #[test]
    fn banners_for_buttons_but_not_volume() {
        let mut st = reading(ON).status;
        assert_eq!(banner(st, 40), None, "volume up");
        st.event = Event::ChatButton;
        assert_eq!(banner(st, 60), Some(("CHAT", "Game 50%  ·  Chat 100%".into())));
        st.event = Event::MuteButton;
        st.mic_muted = true;
        assert_eq!(banner(st, 40), Some(("MICROPHONE", "Muted".into())));
    }
}
