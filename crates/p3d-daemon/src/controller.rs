//! Application state and behaviour: the glue between core, engine and platform.
use crate::{apo, event::Event};
use p3d_core::{
    action::Action,
    apply::{self, Prefs},
    auto_switch::{AutoSwitch, Switch},
    battery::BatteryAlert,
    buttons::{self, Button, ButtonAction},
    dsp::Params,
    mixer::{self, Role},
    settings::Settings,
    summary,
};
use p3d_engine::{audio, device};
use p3d_platform as platform;
use serde::Serialize;
use serde_json::json;
use std::sync::{
    atomic::{AtomicBool, Ordering::Relaxed},
    mpsc, Arc, Mutex,
};
use std::{path::PathBuf, thread, time::Duration};

const VOLUME_MUTE: u16 = 0xAD;
const SNIP: [u16; 3] = [0x5B, 0x10, 0x53];

pub type Sink = Box<dyn Fn(Event) + Send + Sync>;

pub struct Core {
    pub(crate) settings: Mutex<Settings>,
    pub(crate) engine: audio::Engine,
    pub(crate) device: device::Monitor,
    pub(crate) dir: PathBuf,
    notice: Mutex<Option<String>>,
    dirty: AtomicBool,
    /// Wakes the worker so mixer changes apply at once.
    wake: Mutex<mpsc::Sender<()>>,
    last_press: Mutex<Option<Press>>,
    /// Cached: asking the system for it starts a process on Windows.
    pub(crate) autostart: AtomicBool,
    /// Held while the worker changes other programs; true once shutting down.
    stopping: Mutex<bool>,
    sink: Arc<Sink>,
}

/// The latest CHAT/GAME press, shown on the Buttons page.
#[derive(Clone, Copy, Serialize)]
struct Press {
    button: Button,
    at: u64,
    count: u64,
}

pub fn now() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}

/// Equalizer APO takes over the tone controls when present, so they are not applied twice.
pub fn engine_params(p: &Params) -> Params {
    let mut p = p.clone();
    if apo::write(&p) {
        (p.eq, p.bass, p.treble, p.preamp) = ([0.0; 10], 0.0, 0.0, 0.0);
    }
    p
}

impl Core {
    pub fn new(
        settings: Settings,
        engine: audio::Engine,
        device: device::Monitor,
        dir: PathBuf,
        notice: Option<String>,
        wake: mpsc::Sender<()>,
        sink: Arc<Sink>,
    ) -> Self {
        Self {
            settings: Mutex::new(settings),
            engine,
            device,
            dir,
            notice: Mutex::new(notice),
            dirty: AtomicBool::new(true),
            wake: Mutex::new(wake),
            last_press: Mutex::new(None),
            autostart: AtomicBool::new(platform::autostart_enabled()),
            stopping: Mutex::new(false),
            sink,
        }
    }

    pub fn emit(&self, event: Event) {
        (self.sink)(event);
    }

    fn wake(&self) {
        let _ = self.wake.lock().unwrap().send(());
    }

    /// Every settings mutation goes through here.
    pub fn edit<T>(&self, f: impl FnOnce(&mut Settings) -> T) -> T {
        let result = {
            let mut s = self.settings.lock().unwrap();
            let result = f(&mut s);
            self.engine.set_params(engine_params(&s.params));
            self.engine.set_mic(s.mic.clone());
            self.engine.route(s.routing.clone());
            result
        };
        self.dirty.store(true, Relaxed);
        self.wake();
        self.emit(Event::Changed);
        result
    }

    pub fn save(&self) {
        if self.dirty.swap(false, Relaxed) {
            let s = self.settings.lock().unwrap().clone();
            if let Err(e) = s.save(&self.dir.join("settings.json")) {
                log::error!("Saving settings: {e}");
                *self.notice.lock().unwrap() = Some(format!("Could not save settings: {e}"));
            }
        }
    }

    pub fn snapshot(&self) -> serde_json::Value {
        let device = self.device.state.lock().unwrap().clone();
        let reading = |seen: device::Seen| summary::Reading {
            status: seen.status,
            at: seen.at,
        };
        let observed = summary::Observed {
            dongle: device.dongle,
            live: device.live.map(reading),
            last: device.last.map(reading),
            battery_settling: device.battery_settling,
        };
        json!({
            "settings": *self.settings.lock().unwrap(),
            "headset": summary::headset(observed, now()),
            "device": device,
            "engine": *self.engine.status.lock().unwrap(),
            "notice": *self.notice.lock().unwrap(),
            "micMuted": self.engine.shared.mic_muted.load(Relaxed),
            "lastPress": *self.last_press.lock().unwrap(),
            "autostart": self.autostart.load(Relaxed),
            "apoActive": apo::dir().is_some(),
            "os": std::env::consts::OS,
            "version": env!("CARGO_PKG_VERSION"),
        })
    }

    pub fn set_mic_muted(&self, muted: bool) {
        self.engine.shared.mic_muted.store(muted, Relaxed);
        self.emit(Event::Changed);
    }

    fn toggle_mic_muted(&self) {
        self.engine.shared.mic_muted.fetch_xor(true, Relaxed);
        self.emit(Event::Changed);
    }

    pub fn test_tone(&self, channel: u8) -> Result<(), String> {
        let output = self
            .settings
            .lock()
            .unwrap()
            .routing
            .output
            .clone()
            .ok_or("Choose your headset as the output first")?;
        self.engine.test_tone(output, channel);
        Ok(())
    }

    /// Global shortcut by index, in the order `platform::hotkeys` defines.
    pub fn shortcut(&self, index: usize) {
        match index {
            0 => self.edit(apply::toggle_bypass),
            1 => self.edit(apply::next_preset),
            2 => self.toggle_mic_muted(),
            3 => self.edit(apply::balance_toward_game),
            4 => self.edit(apply::balance_toward_chat),
            _ => {}
        }
    }

    pub fn button_action(&self, button: Button) -> ButtonAction {
        let s = self.settings.lock().unwrap();
        match button {
            Button::Chat => s.button_chat.clone(),
            Button::Game => s.button_game.clone(),
        }
    }

    /// Put other applications' volumes and the default device back before exiting.
    pub fn shutdown(&self) {
        *self.stopping.lock().unwrap() = true;
        self.wake();
        mix(self, false);
        if self.engine.status.lock().unwrap().output_running {
            point_output(self, false);
        }
        self.dirty.store(true, Relaxed);
        self.save();
    }
}

pub fn button_pressed(core: &Core, button: Button) {
    {
        let mut last = core.last_press.lock().unwrap();
        let count = last.map_or(1, |p| p.count + 1);
        *last = Some(Press {
            button,
            at: now(),
            count,
        });
    }
    run_action(core, button, core.button_action(button));
    core.emit(Event::Changed);
}

fn notify(core: &Core, body: impl Into<String>) {
    core.emit(Event::Notify { body: body.into() });
}

fn battery_text(core: &Core) -> String {
    let live = core.device.state.lock().unwrap().live;
    match live.map(|l| l.status) {
        Some(s) if s.charging => "Headset is charging".into(),
        Some(s) => s
            .battery
            .map_or("Battery level unknown".into(), |b| format!("Battery {b}%")),
        None => "No battery report yet".into(),
    }
}

pub fn run_action(core: &Core, button: Button, action: ButtonAction) {
    match action {
        ButtonAction::Nothing => {}
        ButtonAction::Balance => core.edit(|s| {
            s.balance = buttons::step(s.balance, button);
            s.mixer_on = true;
        }),
        ButtonAction::NextPreset => core.edit(apply::next_preset),
        ButtonAction::PrevPreset => core.edit(apply::previous_preset),
        ButtonAction::Preset { name } => core.edit(|s| apply::choose_preset(s, &name)),
        ButtonAction::Bypass => core.edit(apply::toggle_bypass),
        ButtonAction::MicMute => core.toggle_mic_muted(),
        ButtonAction::PlayPause => platform::tap(&[platform::PLAY_PAUSE]),
        ButtonAction::NextTrack => platform::tap(&[platform::NEXT_TRACK]),
        ButtonAction::PrevTrack => platform::tap(&[platform::PREV_TRACK]),
        ButtonAction::VolumeMute => platform::tap(&[VOLUME_MUTE]),
        ButtonAction::Screenshot => platform::tap(&SNIP),
        ButtonAction::ShowApp => core.emit(Event::Show),
        ButtonAction::BatteryStatus => notify(core, battery_text(core)),
        // The system opens the file with whatever it associates with it.
        ButtonAction::Run { path } => {
            if !std::path::Path::new(&path).is_file() {
                notify(core, format!("Button file not found: {path}"));
            } else if let Err(e) = platform::open(&path) {
                notify(core, format!("Could not open file: {e}"));
            }
        }
        ButtonAction::Keys { keys } => match buttons::parse_keys(&keys) {
            Ok(codes) => platform::tap(&codes),
            Err(e) => log::warn!("Button keys: {e}"),
        },
    }
}

#[derive(Serialize)]
pub struct MixerApp {
    exe: String,
    role: Role,
    level: f32,
    volume: f32,
}

pub fn mixer_apps(core: &Core) -> Result<Vec<MixerApp>, String> {
    let live = platform::list()?;
    let s = core.settings.lock().unwrap();
    Ok(live
        .into_iter()
        .map(|a| MixerApp {
            role: s
                .roles
                .get(&a.exe)
                .copied()
                .unwrap_or_else(|| mixer::default_role(&a.exe)),
            level: s
                .levels
                .get(&a.exe)
                .or_else(|| s.baseline.get(&a.exe))
                .copied()
                .unwrap_or(a.volume),
            volume: a.volume,
            exe: a.exe,
        })
        .collect())
}

pub fn act(core: &Core, action: Action) -> Result<(), String> {
    match action {
        Action::Params { params } => core.edit(|s| apply::set_params(s, params)),
        Action::Preset { name } => core.edit(|s| apply::choose_preset(s, &name)),
        Action::SavePreset { name } => {
            // Checked on a copy first, so a refused name changes nothing.
            apply::save_preset(&mut core.settings.lock().unwrap().clone(), &name)?;
            core.edit(|s| apply::save_preset(s, &name))?;
        }
        Action::DeletePreset { name } => core.edit(|s| apply::delete_preset(s, &name)),
        Action::PresetApps { name, apps } => core.edit(|s| apply::set_preset_apps(s, &name, &apps)),
        Action::Mic { params } => core.edit(|s| s.mic = params),
        Action::MicProfile { name } => core.edit(|s| apply::load_mic_profile(s, &name)),
        Action::SaveMicProfile { name } => {
            let name = apply::clean_name(&name)?;
            core.edit(|s| apply::save_mic_profile(s, &name))?;
        }
        Action::Routing { mut routing } => {
            if routing.engine_on && routing.source.is_none() {
                routing.source = audio::devices()
                    .outputs
                    .into_iter()
                    .find(|n| n.to_lowercase().contains("cable input"));
            }
            core.edit(|s| s.routing = routing)
        }
        Action::Role { exe, role } => core.edit(|s| {
            s.roles.insert(exe, role);
            s.mixer_on = true;
        }),
        Action::Level { exe, level } => core.edit(|s| {
            s.levels.insert(exe, level.clamp(0.0, 1.0));
            s.mixer_on = true;
        }),
        Action::Prefs {
            mixer_on,
            balance,
            auto_switch,
            accent,
            close_to_tray,
            shortcuts,
            battery_alert,
        } => core.edit(|s| {
            apply::set_prefs(
                s,
                Prefs {
                    mixer_on,
                    balance,
                    auto_switch,
                    accent,
                    close_to_tray,
                    shortcuts,
                    battery_alert,
                },
            )
        }),
        Action::MicMute { muted } => core.set_mic_muted(muted),
        Action::Buttons { chat, game, swap } => {
            for action in [&chat, &game] {
                apply::check_keys(action)?;
                if let ButtonAction::Run { path } = action {
                    let p = std::path::Path::new(path);
                    if !p.is_absolute() || !p.is_file() {
                        return Err("Choose a file that exists".into());
                    }
                }
            }
            core.edit(|s| {
                s.button_chat = chat;
                s.button_game = game;
                s.swap_buttons = swap;
            });
        }
    }
    Ok(())
}

pub fn report(core: &Core) -> String {
    let dev = core.device.state.lock().unwrap().clone();
    let engine = core.engine.status.lock().unwrap().clone();
    let d = audio::devices();
    let reports: Vec<String> = core.device.log.lock().unwrap().iter().cloned().collect();
    let apps = platform::list().map(|a| a.len().to_string()).unwrap_or_else(|e| e);
    format!(
        "PULSE 3D Control Center {}\n\nHID\n{}\n\nAudio engine\n{}\n\nPlayback devices\n{}\n\nRecording devices\n{}\n\nApps with audio sessions: {apps}\n\nRaw status reports (unix time, bytes)\n{}\n",
        env!("CARGO_PKG_VERSION"),
        serde_json::to_string_pretty(&dev).unwrap_or_default(),
        serde_json::to_string_pretty(&engine).unwrap_or_default(),
        d.outputs.join("\n"), d.inputs.join("\n"), reports.join("\n"),
    )
}

/// Apply the mixer plan once. `on` false restores whatever is still pending.
fn mix(core: &Core, on: bool) {
    let s = core.settings.lock().unwrap().clone();
    if !on && s.baseline.is_empty() {
        return;
    }
    let live = match platform::list() {
        Ok(l) => l.into_iter().map(|a| (a.exe, a.volume)).collect::<Vec<_>>(),
        Err(e) => return log::warn!("Mixer: {e}"),
    };
    let plan = mixer::plan(on, s.balance, &live, &s.roles, &s.levels, &s.baseline);
    // Record originals on disk before changing anything, so a crash can't lose them.
    if !plan.remember.is_empty() {
        core.settings.lock().unwrap().baseline.extend(plan.remember);
        core.dirty.store(true, Relaxed);
        core.save();
    }
    if let Err(e) = platform::apply(&plan.set) {
        return log::warn!("Mixer: {e}");
    }
    if !plan.forget.is_empty() {
        let mut s = core.settings.lock().unwrap();
        for exe in plan.forget {
            s.baseline.remove(&exe);
        }
        core.dirty.store(true, Relaxed);
    }
}

/// While processing runs, apps must play into the cable; otherwise into the headset.
fn point_output(core: &Core, at_cable: bool) {
    let r = core.settings.lock().unwrap().routing.clone();
    let Some(cable) = r.source.filter(|n| n.to_lowercase().contains("cable")) else {
        return;
    };
    let mut wanted: Vec<String> = if at_cable {
        vec![cable]
    } else {
        r.output.into_iter().collect()
    };
    // Headset unplugged: fall back to any real device rather than leave silence.
    if !at_cable {
        wanted.extend(
            audio::devices()
                .outputs
                .into_iter()
                .filter(|n| !n.to_lowercase().contains("cable")),
        );
    }
    for name in wanted {
        match platform::set_default(&name) {
            Ok(()) => return,
            Err(e) => log::warn!("Default device: {e}"),
        }
    }
}

fn battery_reminder(core: &Core, alert: &mut BatteryAlert) {
    let threshold = core.settings.lock().unwrap().battery_alert;
    let live = core.device.state.lock().unwrap().live;
    let Some(level) = live.and_then(|l| alert.check(l.status, threshold)) else {
        return;
    };
    notify(core, format!("Battery low: {level}%. Time to charge."));
    core.emit(Event::Banner {
        title: "BATTERY LOW".into(),
        detail: format!("{level}% · time to charge"),
    });
    platform::chime();
}

fn follow_foreground(core: &Core, auto: &mut AutoSwitch) {
    let enabled = core.settings.lock().unwrap().auto_switch;
    let exe = if enabled { platform::foreground_exe() } else { None };
    let switch = auto.step(enabled, exe.as_deref(), &core.settings.lock().unwrap());
    match switch {
        Some(Switch::Apply(name)) => core.edit(|s| apply::apply_preset(s, &name)),
        Some(Switch::Restore { params, preset }) => core.edit(|s| {
            s.params = *params;
            s.preset = preset;
        }),
        None => {}
    }
}

/// Mixer enforcement, per-app preset switching and debounced saving.
pub fn worker(core: Arc<Core>, wake: mpsc::Receiver<()>) {
    let mut auto = AutoSwitch::default();
    let mut battery = BatteryAlert::default();
    let mut switched = false;
    loop {
        if wake.recv_timeout(Duration::from_millis(1500)).is_ok() {
            // Coalesce the burst a slider drag produces.
            thread::sleep(Duration::from_millis(120));
        }
        while wake.try_recv().is_ok() {}
        // Not held across `edit`, which `shutdown` never calls.
        let stopping = core.stopping.lock().unwrap();
        if *stopping {
            return;
        }
        let running = core.engine.status.lock().unwrap().output_running;
        if running != switched {
            switched = running;
            point_output(&core, running);
        }
        let on = core.settings.lock().unwrap().mixer_on;
        mix(&core, on);
        battery_reminder(&core, &mut battery);
        follow_foreground(&core, &mut auto);
        core.save();
    }
}
