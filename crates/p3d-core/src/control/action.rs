//! Messages the interface sends to change state.
use crate::{buttons::ButtonAction, dsp::Params, mic::MicParams, mixer::Role, settings::Routing};
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(tag = "type", rename_all = "camelCase", rename_all_fields = "camelCase")]
pub enum Action {
    Params {
        params: Params,
    },
    Preset {
        name: String,
    },
    SavePreset {
        name: String,
    },
    DeletePreset {
        name: String,
    },
    PresetApps {
        name: String,
        apps: Vec<String>,
    },
    Mic {
        params: MicParams,
    },
    MicProfile {
        name: String,
    },
    SaveMicProfile {
        name: String,
    },
    Routing {
        routing: Routing,
    },
    Role {
        exe: String,
        role: Role,
    },
    Level {
        exe: String,
        level: f32,
    },
    Prefs {
        mixer_on: bool,
        balance: u8,
        auto_switch: bool,
        accent: String,
        close_to_tray: bool,
        shortcuts: bool,
        battery_alert: Option<u8>,
    },
    MicMute {
        muted: bool,
    },
    Buttons {
        chat: ButtonAction,
        game: ButtonAction,
        swap: bool,
    },
}
