//! Pure state changes behind every interface action, headset button and shortcut.
use crate::{
    buttons::{self, ButtonAction},
    dsp::Params,
    settings::{MicProfile, Preset, Settings},
};

const NAME_LIMIT: usize = 40;
const BALANCE_STEP: u8 = 10;
const BALANCE_MAX: u8 = 80;

/// The preference group the interface sends as one message.
#[derive(Debug, Clone)]
pub struct Prefs {
    pub mixer_on: bool,
    pub balance: u8,
    pub auto_switch: bool,
    pub accent: String,
    pub close_to_tray: bool,
    pub shortcuts: bool,
    pub battery_alert: Option<u8>,
}

pub fn clean_name(name: &str) -> Result<String, String> {
    let name: String = name.trim().chars().take(NAME_LIMIT).collect();
    if name.is_empty() {
        Err("Enter a name".into())
    } else {
        Ok(name)
    }
}

/// Load a preset's sound without touching the bypass switch.
pub fn apply_preset(s: &mut Settings, name: &str) {
    if let Some(p) = s.presets.iter().find(|p| p.name == name) {
        let bypass = s.params.bypass;
        s.params = p.params.clone();
        s.params.bypass = bypass;
        s.preset = p.name.clone();
    }
}

/// A preset the person picked, which also becomes the one to return to.
pub fn choose_preset(s: &mut Settings, name: &str) {
    apply_preset(s, name);
    s.default_preset = s.preset.clone();
}

fn neighbour(s: &Settings, step: isize) -> Option<String> {
    let count = s.presets.len() as isize;
    if count == 0 {
        return None;
    }
    let index = s
        .presets
        .iter()
        .position(|p| p.name == s.preset)
        .map_or(0, |i| (i as isize + step).rem_euclid(count));
    Some(s.presets[index as usize].name.clone())
}

pub fn next_preset(s: &mut Settings) {
    if let Some(name) = neighbour(s, 1) {
        choose_preset(s, &name);
    }
}

pub fn previous_preset(s: &mut Settings) {
    if let Some(name) = neighbour(s, -1) {
        choose_preset(s, &name);
    }
}

pub fn set_params(s: &mut Settings, params: Params) {
    s.params = params.sanitised();
}

/// Save the current sound under `name`, keeping any programs already linked to it.
pub fn save_preset(s: &mut Settings, name: &str) -> Result<(), String> {
    let name = clean_name(name)?;
    if s.presets.iter().any(|p| p.builtin && p.name == name) {
        return Err("Built-in presets can't be overwritten; pick another name".into());
    }
    let apps = s
        .presets
        .iter()
        .find(|p| p.name == name)
        .map(|p| p.apps.clone())
        .unwrap_or_default();
    s.presets.retain(|p| p.name != name);
    let mut params = s.params.clone();
    params.bypass = false;
    s.presets.push(Preset {
        name: name.clone(),
        params,
        builtin: false,
        apps,
    });
    s.preset = name.clone();
    s.default_preset = name;
    Ok(())
}

pub fn delete_preset(s: &mut Settings, name: &str) {
    s.presets.retain(|p| p.builtin || p.name != name);
    if s.preset == name {
        s.preset = "Flat".into();
    }
    if s.default_preset == name {
        s.default_preset = "Flat".into();
    }
}

/// Link programs to a preset. Each program belongs to one preset only.
pub fn set_preset_apps(s: &mut Settings, name: &str, apps: &[String]) {
    let apps: Vec<String> = apps
        .iter()
        .map(|a| a.trim().to_lowercase())
        .filter(|a| !a.is_empty())
        .collect();
    for p in &mut s.presets {
        if p.name == name {
            p.apps.clone_from(&apps);
        } else {
            p.apps.retain(|a| !apps.contains(a));
        }
    }
}

pub fn load_mic_profile(s: &mut Settings, name: &str) {
    if let Some(p) = s.mic_profiles.iter().find(|p| p.name == name) {
        s.mic = p.params.clone();
    }
}

pub fn save_mic_profile(s: &mut Settings, name: &str) -> Result<(), String> {
    let name = clean_name(name)?;
    s.mic_profiles.retain(|p| p.name != name);
    let params = s.mic.clone();
    s.mic_profiles.push(MicProfile { name, params });
    Ok(())
}

pub fn set_prefs(s: &mut Settings, p: Prefs) {
    // Moving the balance switches the mixer on by itself.
    s.mixer_on = p.mixer_on || (!s.mixer_on && p.balance != s.balance);
    s.balance = p.balance.min(BALANCE_MAX);
    s.auto_switch = p.auto_switch;
    s.accent = p.accent;
    s.close_to_tray = p.close_to_tray;
    s.shortcuts = p.shortcuts;
    if let Some(v) = p.battery_alert {
        s.battery_alert = v.min(90);
    }
}

/// Reject key combinations that can't be typed. File paths are checked by the caller.
pub fn check_keys(action: &ButtonAction) -> Result<(), String> {
    match action {
        ButtonAction::Keys { keys } => buttons::parse_keys(keys).map(drop),
        _ => Ok(()),
    }
}

pub fn toggle_bypass(s: &mut Settings) {
    s.params.bypass = !s.params.bypass;
}

pub fn balance_toward_game(s: &mut Settings) {
    s.balance = s.balance.saturating_sub(BALANCE_STEP);
}

pub fn balance_toward_chat(s: &mut Settings) {
    s.balance = s.balance.saturating_add(BALANCE_STEP).min(BALANCE_MAX);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn prefs(s: &Settings) -> Prefs {
        Prefs {
            mixer_on: s.mixer_on,
            balance: s.balance,
            auto_switch: s.auto_switch,
            accent: s.accent.clone(),
            close_to_tray: s.close_to_tray,
            shortcuts: s.shortcuts,
            battery_alert: None,
        }
    }

    #[test]
    fn names_are_trimmed_and_limited() {
        assert_eq!(clean_name("  Mine ").unwrap(), "Mine");
        assert_eq!(clean_name(&"x".repeat(99)).unwrap().len(), 40);
        assert!(clean_name("   ").is_err());
    }

    #[test]
    fn choosing_a_preset_keeps_bypass() {
        let mut s = Settings::default();
        s.params.bypass = true;
        choose_preset(&mut s, "Movie");
        assert_eq!((s.preset.as_str(), s.default_preset.as_str()), ("Movie", "Movie"));
        assert!(s.params.bypass && s.params.surround);
    }

    #[test]
    fn unknown_preset_changes_nothing() {
        let mut s = Settings::default();
        let before = s.clone();
        choose_preset(&mut s, "Nope");
        assert_eq!(s, before);
    }

    #[test]
    fn next_and_previous_wrap_around() {
        let mut s = Settings::default();
        previous_preset(&mut s);
        assert_eq!(s.preset, "Movie");
        next_preset(&mut s);
        assert_eq!(s.preset, "Flat");
        next_preset(&mut s);
        assert_eq!(s.preset, "Gaming");
    }

    #[test]
    fn saving_keeps_linked_programs_and_protects_builtins() {
        let mut s = Settings::default();
        assert!(save_preset(&mut s, "Flat").is_err());
        s.params.bypass = true;
        save_preset(&mut s, "Mine").unwrap();
        set_preset_apps(&mut s, "Mine", &["A.exe".into()]);
        s.params.bass = 6.0;
        save_preset(&mut s, "Mine").unwrap();
        let mine: Vec<_> = s.presets.iter().filter(|p| p.name == "Mine").collect();
        assert_eq!(mine.len(), 1);
        assert_eq!(mine[0].apps, ["a.exe"]);
        assert_eq!((mine[0].params.bass, mine[0].params.bypass), (6.0, false));
    }

    #[test]
    fn deleting_the_active_preset_falls_back_to_flat() {
        let mut s = Settings::default();
        save_preset(&mut s, "Mine").unwrap();
        delete_preset(&mut s, "Mine");
        assert_eq!((s.preset.as_str(), s.default_preset.as_str()), ("Flat", "Flat"));
        delete_preset(&mut s, "Gaming");
        assert_eq!(s.presets.len(), 4, "built-ins stay");
    }

    #[test]
    fn a_program_belongs_to_one_preset() {
        let mut s = Settings::default();
        set_preset_apps(&mut s, "Gaming", &[" Game.EXE ".into(), "".into()]);
        set_preset_apps(&mut s, "Music", &["game.exe".into()]);
        assert_eq!(s.preset_for("game.exe").unwrap().name, "Music");
        assert!(s.presets[1].apps.is_empty());
    }

    #[test]
    fn mic_profiles_load_and_replace() {
        let mut s = Settings::default();
        load_mic_profile(&mut s, "Team chat");
        assert!(s.mic.gate);
        s.mic.gain = 3.0;
        save_mic_profile(&mut s, "Team chat").unwrap();
        assert_eq!(s.mic_profiles.len(), 3);
        assert_eq!(s.mic_profiles.last().unwrap().params.gain, 3.0);
        assert!(save_mic_profile(&mut s, "").is_err());
    }

    #[test]
    fn moving_the_balance_switches_the_mixer_on() {
        let mut s = Settings::default();
        let p = Prefs {
            balance: 60,
            ..prefs(&s)
        };
        set_prefs(&mut s, p);
        assert!(s.mixer_on);
        let p = Prefs {
            mixer_on: false,
            ..prefs(&s)
        };
        set_prefs(&mut s, p);
        assert!(!s.mixer_on, "switching off by hand must stick");
    }

    #[test]
    fn prefs_are_clamped() {
        let mut s = Settings::default();
        let p = Prefs {
            balance: 250,
            battery_alert: Some(200),
            ..prefs(&s)
        };
        set_prefs(&mut s, p);
        assert_eq!((s.balance, s.battery_alert), (80, 90));
    }

    #[test]
    fn balance_steps_stop_at_the_ends() {
        let mut s = Settings::default();
        for _ in 0..12 {
            balance_toward_chat(&mut s);
        }
        assert_eq!(s.balance, 80);
        for _ in 0..12 {
            balance_toward_game(&mut s);
        }
        assert_eq!(s.balance, 0);
    }

    #[test]
    fn bad_shortcuts_are_refused() {
        assert!(check_keys(&ButtonAction::Keys { keys: "Ctrl".into() }).is_err());
        assert!(check_keys(&ButtonAction::Keys { keys: "Ctrl+M".into() }).is_ok());
        assert!(check_keys(&ButtonAction::Bypass).is_ok());
    }
}
