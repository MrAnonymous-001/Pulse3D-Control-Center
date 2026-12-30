use crate::{buttons::ButtonAction, dsp::Params, mic::MicParams, mixer::Role};
use serde::{Deserialize, Serialize};
use std::{collections::BTreeMap, fs, io, path::Path};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Preset {
    pub name: String,
    pub params: Params,
    #[serde(default)]
    pub builtin: bool,
    /// Executables that switch to this preset when in the foreground.
    #[serde(default)]
    pub apps: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct MicProfile {
    pub name: String,
    pub params: MicParams,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct Routing {
    /// Virtual cable playback device whose audio is processed.
    pub source: Option<String>,
    /// Headset playback device.
    pub output: Option<String>,
    pub mic: Option<String>,
    /// Second virtual cable that chat apps use as their microphone.
    pub mic_output: Option<String>,
    pub engine_on: bool,
    pub mic_on: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct Settings {
    pub params: Params,
    pub preset: String,
    pub default_preset: String,
    pub presets: Vec<Preset>,
    pub mic: MicParams,
    pub mic_profiles: Vec<MicProfile>,
    pub routing: Routing,
    pub roles: BTreeMap<String, Role>,
    pub levels: BTreeMap<String, f32>,
    /// Volumes to put back; see `mixer::plan`.
    pub baseline: BTreeMap<String, f32>,
    pub mixer_on: bool,
    pub button_chat: ButtonAction,
    pub button_game: ButtonAction,
    pub swap_buttons: bool,
    /// Read from 0.1.x files only.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub follow_buttons: Option<bool>,
    pub balance: u8,
    pub auto_switch: bool,
    pub accent: String,
    pub close_to_tray: bool,
    pub shortcuts: bool,
    /// Notify at or below this battery percent; 0 is off.
    pub battery_alert: u8,
}

fn builtin(name: &str, eq: [f32; 10], bass: f32, treble: f32, clarity: f32, surround: bool) -> Preset {
    let preamp = -(eq.iter().cloned().fold(0.0, f32::max).max(bass) * 0.5);
    Preset {
        name: name.into(),
        params: Params {
            eq,
            bass,
            treble,
            clarity,
            surround,
            preamp,
            ..Default::default()
        },
        builtin: true,
        apps: vec![],
    }
}

pub fn builtin_presets() -> Vec<Preset> {
    vec![
        builtin("Flat", [0.0; 10], 0.0, 0.0, 0.0, false),
        builtin(
            "Gaming",
            [-2.0, -1.0, 0.0, -1.0, 0.0, 1.0, 3.0, 4.0, 2.0, 1.0],
            0.0,
            0.0,
            0.4,
            true,
        ),
        builtin(
            "Music",
            [3.0, 2.0, 1.0, 0.0, -1.0, 0.0, 1.0, 2.0, 3.0, 2.0],
            2.0,
            0.0,
            0.1,
            false,
        ),
        builtin(
            "Movie",
            [4.0, 3.0, 1.0, -1.0, 0.0, 2.0, 2.0, 1.0, 1.0, 0.0],
            2.0,
            0.0,
            0.3,
            true,
        ),
    ]
}

impl Default for Settings {
    fn default() -> Self {
        let mp = |name: &str, params| MicProfile {
            name: name.into(),
            params,
        };
        Self {
            params: Params::default(),
            preset: "Flat".into(),
            default_preset: "Flat".into(),
            presets: builtin_presets(),
            mic: MicParams::default(),
            mic_profiles: vec![
                mp(
                    "Natural",
                    MicParams {
                        suppression: false,
                        voice: 0.0,
                        ..Default::default()
                    },
                ),
                mp(
                    "Team chat",
                    MicParams {
                        gate: true,
                        voice: 0.4,
                        ..Default::default()
                    },
                ),
                mp(
                    "Noisy room",
                    MicParams {
                        gate: true,
                        gate_threshold: -35.0,
                        voice: 0.6,
                        ..Default::default()
                    },
                ),
            ],
            routing: Routing::default(),
            roles: BTreeMap::new(),
            levels: BTreeMap::new(),
            baseline: BTreeMap::new(),
            mixer_on: false,
            button_chat: ButtonAction::Balance,
            button_game: ButtonAction::Balance,
            swap_buttons: false,
            follow_buttons: None,
            balance: 40,
            auto_switch: true,
            accent: "#7c6cff".into(),
            close_to_tray: true,
            shortcuts: true,
            battery_alert: 20,
        }
    }
}

impl Settings {
    /// Missing file gives defaults. A corrupt file is kept aside, never overwritten silently.
    pub fn load(path: &Path) -> (Self, Option<String>) {
        match fs::read_to_string(path) {
            Ok(s) => match serde_json::from_str(&s) {
                Ok(v) => (Self::repaired(v), None),
                Err(e) => {
                    let bak = path.with_extension("corrupt.json");
                    let _ = fs::rename(path, &bak);
                    (
                        Self::default(),
                        Some(format!(
                            "Settings were unreadable ({e}); saved a copy as {}",
                            bak.display()
                        )),
                    )
                }
            },
            Err(e) if e.kind() == io::ErrorKind::NotFound => (Self::default(), None),
            Err(e) => (Self::default(), Some(format!("Could not read settings: {e}"))),
        }
    }

    fn repaired(mut s: Self) -> Self {
        for (i, b) in builtin_presets().into_iter().enumerate() {
            if !s.presets.iter().any(|p| p.builtin && p.name == b.name) {
                let at = i.min(s.presets.len());
                s.presets.insert(at, b);
            }
        }
        s.balance = s.balance.min(80);
        if s.follow_buttons.take() == Some(false) {
            s.button_chat = ButtonAction::Nothing;
            s.button_game = ButtonAction::Nothing;
        }
        s.params = s.params.sanitised();
        s
    }

    pub fn save(&self, path: &Path) -> io::Result<()> {
        if let Some(d) = path.parent() {
            fs::create_dir_all(d)?;
        }
        let tmp = path.with_extension("tmp");
        fs::write(&tmp, serde_json::to_vec_pretty(self)?)?;
        fs::rename(tmp, path)
    }

    pub fn export_presets(&self) -> String {
        let user: Vec<&Preset> = self.presets.iter().filter(|p| !p.builtin).collect();
        serde_json::to_string_pretty(&user).unwrap_or_default()
    }

    /// Returns how many presets were imported. Built-ins are never replaced.
    pub fn import_presets(&mut self, json: &str) -> Result<usize, String> {
        let list: Vec<Preset> = serde_json::from_str(json).map_err(|e| format!("Not a preset file: {e}"))?;
        let mut n = 0;
        for mut p in list.into_iter().take(200) {
            p.name = p.name.trim().chars().take(40).collect();
            if p.name.is_empty() || self.presets.iter().any(|x| x.builtin && x.name == p.name) {
                continue;
            }
            p.builtin = false;
            p.params = p.params.sanitised();
            self.presets.retain(|x| x.name != p.name);
            self.presets.push(p);
            n += 1;
        }
        Ok(n)
    }

    /// Preset that should be active while `exe` is in the foreground.
    pub fn preset_for(&self, exe: &str) -> Option<&Preset> {
        self.presets
            .iter()
            .find(|p| p.apps.iter().any(|a| a.eq_ignore_ascii_case(exe)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn roundtrip_and_corrupt_recovery() {
        let dir = std::env::temp_dir().join(format!("p3d-test-{}", std::process::id()));
        let path = dir.join("s.json");
        let s = Settings {
            accent: "#ff0000".into(),
            ..Default::default()
        };
        s.save(&path).unwrap();
        s.save(&path).unwrap(); // overwrite must work
        assert_eq!(Settings::load(&path).0, s);
        std::fs::write(&path, "{nope").unwrap();
        let (d, warn) = Settings::load(&path);
        assert_eq!(d, Settings::default());
        assert!(warn.is_some() && path.with_extension("corrupt.json").exists());
        std::fs::remove_dir_all(dir).unwrap();
    }
    #[test]
    fn incomplete_file_is_repaired() {
        let path = std::env::temp_dir().join(format!("p3d-repair-{}.json", std::process::id()));
        std::fs::write(&path, r#"{"presets":[],"balance":250}"#).unwrap();
        let (s, warn) = Settings::load(&path);
        assert!(warn.is_none());
        assert_eq!((s.presets.len(), s.balance), (4, 80));
        std::fs::remove_file(path).unwrap();
    }
    #[test]
    fn old_follow_toggle_is_carried_over() {
        let path = std::env::temp_dir().join(format!("p3d-old-{}.json", std::process::id()));
        std::fs::write(&path, r#"{"followButtons":false}"#).unwrap();
        let s = Settings::load(&path).0;
        assert_eq!(
            (s.button_chat, s.button_game),
            (ButtonAction::Nothing, ButtonAction::Nothing)
        );
        std::fs::remove_file(path).unwrap();
    }
    #[test]
    fn import_export() {
        let mut a = Settings::default();
        let mut p = a.presets[1].clone();
        p.name = "Mine".into();
        p.builtin = false;
        p.apps = vec!["game.exe".into()];
        a.presets.push(p);
        let mut b = Settings::default();
        assert_eq!(b.import_presets(&a.export_presets()).unwrap(), 1);
        assert_eq!(b.preset_for("GAME.EXE").unwrap().name, "Mine");
        assert_eq!(b.import_presets(r#"[{"name":"Flat","params":{}}]"#).unwrap(), 0);
        assert!(b.import_presets("hello").is_err());
    }
}
