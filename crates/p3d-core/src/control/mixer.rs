//! Software game/chat balance.
use crate::protocol::BALANCE_CENTRE;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Role {
    Game,
    Chat,
    Other,
}

/// `balance` 0..=80, 40 centred. Turning one way only attenuates the other side.
pub fn gains(balance: u8) -> (f32, f32) {
    let b = balance.min(2 * BALANCE_CENTRE) as f32;
    let c = BALANCE_CENTRE as f32;
    let game = if b <= c { 1.0 } else { (2.0 * c - b) / c };
    let chat = if b >= c { 1.0 } else { b / c };
    (game, chat)
}

/// Starting guess for an executable the user has not assigned yet.
pub fn default_role(exe: &str) -> Role {
    const CHAT: [&str; 9] = [
        "discord.exe",
        "discordptb.exe",
        "discordcanary.exe",
        "teams.exe",
        "ms-teams.exe",
        "zoom.exe",
        "skype.exe",
        "ts3client_win64.exe",
        "mumble.exe",
    ];
    if CHAT.contains(&exe.to_ascii_lowercase().as_str()) {
        Role::Chat
    } else {
        Role::Game
    }
}

/// What to set, and which original volumes to remember or forget.
#[derive(Debug, Default, PartialEq)]
pub struct Plan {
    pub set: BTreeMap<String, f32>,
    pub remember: BTreeMap<String, f32>,
    /// Restored apps whose original volume is no longer needed.
    pub forget: Vec<String>,
}

/// `live` is (exe, current volume). `baseline` holds the volume each app had before the
/// mixer first changed it; an entry survives until that app has been seen and restored,
/// because Windows remembers a lowered volume after the app closes.
pub fn plan(
    on: bool,
    balance: u8,
    live: &[(String, f32)],
    roles: &BTreeMap<String, Role>,
    levels: &BTreeMap<String, f32>,
    baseline: &BTreeMap<String, f32>,
) -> Plan {
    let mut plan = Plan::default();
    let (game, chat) = gains(balance);
    for (exe, volume) in live {
        let role = roles.get(exe).copied().unwrap_or_else(|| default_role(exe));
        let original = baseline.get(exe).copied();
        let gain = match role {
            Role::Game => game,
            Role::Chat => chat,
            Role::Other => 1.0,
        };
        // Apps the mixer has no reason to change stay under Windows' own control.
        let managed = on && (gain < 1.0 || levels.contains_key(exe));
        if managed {
            let level = levels.get(exe).copied().or(original).unwrap_or(*volume);
            if original.is_none() {
                plan.remember.insert(exe.clone(), *volume);
            }
            plan.set.insert(exe.clone(), level * gain);
        } else if let Some(v) = original {
            plan.set.insert(exe.clone(), v);
            plan.forget.push(exe.clone());
        }
    }
    plan
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn balance_law() {
        assert_eq!(gains(40), (1.0, 1.0));
        assert_eq!(gains(0), (1.0, 0.0));
        assert_eq!(gains(80), (0.0, 1.0));
        assert_eq!(gains(60), (0.5, 1.0));
        assert_eq!(gains(200), (0.0, 1.0));
    }
    fn map<T: Clone>(v: &[(&str, T)]) -> BTreeMap<String, T> {
        v.iter().map(|(k, x)| (k.to_string(), x.clone())).collect()
    }
    fn live(v: &[(&str, f32)]) -> Vec<(String, f32)> {
        v.iter().map(|(k, x)| (k.to_string(), *x)).collect()
    }
    #[test]
    fn app_closed_while_lowered_is_restored_when_it_returns() {
        let roles = map(&[("g.exe", Role::Game)]);
        let none = BTreeMap::new();
        let p = plan(true, 60, &live(&[("g.exe", 0.8)]), &roles, &none, &none);
        assert_eq!(p.set["g.exe"], 0.4);
        let base = p.remember;
        // Mixer switched off while the game is closed: nothing to do yet, baseline kept.
        assert_eq!(plan(false, 60, &[], &roles, &none, &base), Plan::default());
        // It comes back with the lowered volume Windows remembered.
        let p = plan(false, 60, &live(&[("g.exe", 0.4)]), &roles, &none, &base);
        assert_eq!((p.set["g.exe"], p.forget), (0.8, vec!["g.exe".to_string()]));
    }
    #[test]
    fn moving_an_app_to_other_restores_it_and_levels_do_not_compound() {
        let base = map(&[("g.exe", 0.8f32)]);
        let none = BTreeMap::new();
        let p = plan(
            true,
            60,
            &live(&[("g.exe", 0.4)]),
            &map(&[("g.exe", Role::Game)]),
            &none,
            &base,
        );
        assert_eq!(p.set["g.exe"], 0.4);
        assert!(p.remember.is_empty());
        let p = plan(
            true,
            60,
            &live(&[("g.exe", 0.4)]),
            &map(&[("g.exe", Role::Other)]),
            &none,
            &base,
        );
        assert_eq!(p.set["g.exe"], 0.8);
    }
    #[test]
    fn untouched_apps_are_left_alone() {
        let none = BTreeMap::new();
        assert_eq!(
            plan(true, 0, &live(&[("x.exe", 0.3)]), &BTreeMap::new(), &none, &none),
            Plan::default()
        );
    }
    #[test]
    fn known_chat_apps() {
        assert_eq!(default_role("Discord.exe"), Role::Chat);
        assert_eq!(default_role("game.exe"), Role::Game);
    }
}
