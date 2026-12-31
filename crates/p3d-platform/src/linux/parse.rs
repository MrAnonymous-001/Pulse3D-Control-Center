//! Pure parsing, kept separate so it can be tested without a sound server.

#[derive(Debug, PartialEq)]
pub struct Input {
    pub index: u32,
    pub volume: f32,
    pub exe: String,
}

/// Parse `pactl list sink-inputs`.
pub fn parse_inputs(text: &str) -> Vec<Input> {
    text.split("Sink Input #")
        .skip(1)
        .filter_map(|block| {
            let index = block.lines().next()?.trim().parse().ok()?;
            let line = block.lines().find(|l| l.trim_start().starts_with("Volume:"))?;
            let percent: f32 = line.split('%').next()?.rsplit(' ').next()?.parse().ok()?;
            let exe = block
                .lines()
                .find_map(|l| l.trim().strip_prefix("application.process.binary = "))?;
            Some(Input {
                index,
                volume: percent / 100.0,
                exe: exe.trim_matches('"').to_lowercase(),
            })
        })
        .collect()
}

/// Windows virtual-key code (what the core produces) to an X keysym.
pub fn keysym(code: u16) -> Option<String> {
    let name = match code {
        0x10 => "shift",
        0x11 => "ctrl",
        0x12 => "alt",
        0x5B => "super",
        0xAD => "XF86AudioMute",
        0xB0 => "XF86AudioNext",
        0xB1 => "XF86AudioPrev",
        0xB3 => "XF86AudioPlay",
        0x30..=0x39 | 0x41..=0x5A => return Some(((code as u8) as char).to_ascii_lowercase().to_string()),
        0x70..=0x87 => return Some(format!("F{}", code - 0x6F)),
        _ => return None,
    };
    Some(name.into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_pactl_output() {
        let text = "Sink Input #42\n\tVolume: front-left: 32768 /  50% / -18.06 dB\n\tProperties:\n\t\tapplication.process.binary = \"Discord\"\n";
        assert_eq!(
            parse_inputs(text),
            vec![Input {
                index: 42,
                volume: 0.5,
                exe: "discord".into()
            }]
        );
    }

    #[test]
    fn skips_incomplete_blocks() {
        assert!(parse_inputs("").is_empty());
        assert!(parse_inputs("Sink Input #1\n\tMute: no\n").is_empty());
    }

    #[test]
    fn maps_keys() {
        assert_eq!(keysym(0x4D).as_deref(), Some("m"));
        assert_eq!(keysym(0x7C).as_deref(), Some("F13"));
        assert_eq!(keysym(0x11).as_deref(), Some("ctrl"));
        assert_eq!(keysym(0x01), None);
    }
}
