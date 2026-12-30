//! What the headset's CHAT and GAME buttons do on the PC.
use crate::protocol::Event;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Button {
    Chat,
    Game,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum ButtonAction {
    Nothing,
    #[default]
    Balance,
    NextPreset,
    PrevPreset,
    Preset {
        name: String,
    },
    Bypass,
    MicMute,
    PlayPause,
    NextTrack,
    PrevTrack,
    Keys {
        keys: String,
    },
    Run {
        path: String,
    },
    VolumeMute,
    Screenshot,
    ShowApp,
    BatteryStatus,
}

/// `swap` covers adapters whose two codes are the other way round (published notes disagree).
pub fn pressed(event: Event, swap: bool) -> Option<Button> {
    let button = match event {
        Event::ChatButton => Button::Chat,
        Event::GameButton => Button::Game,
        _ => return None,
    };
    Some(match (button, swap) {
        (b, false) => b,
        (Button::Chat, true) => Button::Game,
        (Button::Game, true) => Button::Chat,
    })
}

/// One balance step toward the side that was pressed (see `mixer::gains`).
pub fn step(balance: u8, button: Button) -> u8 {
    match button {
        Button::Chat => balance.saturating_add(10).min(80),
        Button::Game => balance.saturating_sub(10),
    }
}

/// "Ctrl+Shift+M" to Windows virtual-key codes, modifiers first.
pub fn parse_keys(text: &str) -> Result<Vec<u16>, String> {
    let mut mods = Vec::new();
    let mut key = None;
    for part in text.split('+').map(|p| p.trim().to_ascii_uppercase()) {
        let modifier = match part.as_str() {
            "CTRL" => Some(0x11),
            "SHIFT" => Some(0x10),
            "ALT" => Some(0x12),
            "WIN" => Some(0x5B),
            _ => None,
        };
        if let Some(m) = modifier {
            mods.push(m);
            continue;
        }
        let code = match part.as_bytes() {
            [c @ (b'A'..=b'Z' | b'0'..=b'9')] => *c as u16,
            [b'F', ..] => match part[1..].parse::<u16>() {
                Ok(n @ 1..=24) => 0x70 + n - 1,
                _ => return Err(format!("Unknown key \"{part}\"")),
            },
            _ => return Err(format!("Unknown key \"{part}\". Use e.g. Ctrl+Shift+M or F13")),
        };
        if key.replace(code).is_some() {
            return Err("Use only one key besides Ctrl, Shift, Alt and Win".into());
        }
    }
    mods.push(key.ok_or("Add a key, e.g. Ctrl+Shift+M")?);
    Ok(mods)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn pressing_chat_favours_chat() {
        let b = step(40, pressed(Event::ChatButton, false).unwrap());
        let (game, chat) = crate::mixer::gains(b);
        assert!(game < 1.0 && chat == 1.0);
        assert_eq!(pressed(Event::ChatButton, true), Some(Button::Game));
        assert_eq!(pressed(Event::VolumeUp, false), None);
        assert_eq!((step(80, Button::Chat), step(0, Button::Game)), (80, 0));
    }
    #[test]
    fn key_combos() {
        assert_eq!(parse_keys("ctrl + shift + m").unwrap(), vec![0x11, 0x10, 0x4D]);
        assert_eq!(parse_keys("F13").unwrap(), vec![0x7C]);
        for bad in ["", "Ctrl", "Ctrl+MM", "A+B", "F99"] {
            assert!(parse_keys(bad).is_err(), "{bad}");
        }
    }
}
