#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod audio;
mod device;
mod alert;
mod equalizer { pub mod apo; }
mod input { pub mod keys; }
mod overlay;
use input::keys;
mod sessions;

use p3d_core::{action::Action, buttons::{self, Button, ButtonAction}, dsp::Params, mixer::{self, Role}, settings::{MicProfile, Preset, Settings}};
use serde::Serialize;
use std::sync::{atomic::{AtomicBool, Ordering::Relaxed}, mpsc, Mutex};
use std::{fs, path::PathBuf, thread, time::Duration};
use tauri::menu::{Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Emitter, Manager, State, WindowEvent};
use tauri_plugin_autostart::ManagerExt;
use tauri_plugin_dialog::DialogExt;
use tauri_plugin_notification::NotificationExt;
use tauri_plugin_global_shortcut::{Code, GlobalShortcutExt, Modifiers, Shortcut, ShortcutState};

struct Core {
    settings: Mutex<Settings>,
    engine: audio::Engine,
    device: device::Monitor,
    dir: PathBuf,
    notice: Mutex<Option<String>>,
    dirty: AtomicBool,
    /// Wakes the worker so mixer changes apply at once.
    wake: Mutex<mpsc::Sender<()>>,
    last_press: Mutex<Option<Press>>,
}

impl Core {
    /// Every settings mutation goes through here.
    fn edit(&self, app: &AppHandle, f: impl FnOnce(&mut Settings)) {
        let tray_changed;
        {
            let mut s = self.settings.lock().unwrap();
            let shown = tray_key(&s);
            f(&mut s);
            tray_changed = shown != tray_key(&s);
            self.engine.set_params(engine_params(&s.params));
            self.engine.set_mic(s.mic.clone());
            self.engine.route(s.routing.clone());
        }
        self.dirty.store(true, Relaxed);
        let _ = self.wake.lock().unwrap().send(());
        let _ = app.emit("changed", ());
        if tray_changed {
            if let Err(e) = build_tray_menu(app) {
                log::warn!("Tray menu: {e}");
            }
        }
    }
    fn save(&self) {
        if self.dirty.swap(false, Relaxed) {
            let s = self.settings.lock().unwrap().clone();
            if let Err(e) = s.save(&self.dir.join("settings.json")) {
                log::error!("Saving settings: {e}");
                *self.notice.lock().unwrap() = Some(format!("Could not save settings: {e}"));
            }
        }
    }
}

/// The latest CHAT/GAME press, shown on the Buttons page.
#[derive(Clone, Copy, Serialize)]
struct Press { button: Button, at: u64, count: u64 }

/// Equalizer APO takes over the tone controls when present, so they are not applied twice.
fn engine_params(p: &p3d_core::dsp::Params) -> p3d_core::dsp::Params {
    let mut p = p.clone();
    if equalizer::apo::write(&p) {
        (p.eq, p.bass, p.treble, p.preamp) = ([0.0; 10], 0.0, 0.0, 0.0);
    }
    p
}

#[tauri::command]
fn apo_active() -> bool {
    equalizer::apo::dir().is_some()
}

fn button_pressed(app: &AppHandle, button: Button) {
    let core = app.state::<Core>();
    {
        let mut last = core.last_press.lock().unwrap();
        let count = last.map_or(1, |p| p.count + 1);
        let at = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs());
        *last = Some(Press { button, at, count });
    }
    let action = {
        let s = core.settings.lock().unwrap();
        match button { Button::Chat => s.button_chat.clone(), Button::Game => s.button_game.clone() }
    };
    run_action(app, button, action);
    let _ = app.emit("changed", ());
}

fn notify(app: &AppHandle, body: &str) {
    if let Err(e) = app.notification().builder().title("PULSE 3D").body(body).show() {
        log::warn!("Notification: {e}");
    }
}

fn run_action(app: &AppHandle, button: Button, action: ButtonAction) {
    let core = app.state::<Core>();
    let choose = |s: &mut Settings, name: String| { apply_preset(s, &name); s.default_preset = s.preset.clone(); };
    match action {
        ButtonAction::Nothing => {}
        ButtonAction::Balance => core.edit(app, |s| { s.balance = buttons::step(s.balance, button); s.mixer_on = true; }),
        ButtonAction::NextPreset => core.edit(app, next_preset),
        ButtonAction::PrevPreset => core.edit(app, |s| {
            let n = s.presets.len();
            let i = s.presets.iter().position(|p| p.name == s.preset).map_or(0, |i| (i + n - 1) % n);
            let name = s.presets[i].name.clone();
            choose(s, name);
        }),
        ButtonAction::Preset { name } => core.edit(app, |s| choose(s, name)),
        ButtonAction::Bypass => core.edit(app, |s| s.params.bypass = !s.params.bypass),
        ButtonAction::MicMute => { core.engine.shared.mic_muted.fetch_xor(true, Relaxed); }
        ButtonAction::PlayPause => keys::tap(&[keys::PLAY_PAUSE]),
        ButtonAction::NextTrack => keys::tap(&[keys::NEXT_TRACK]),
        ButtonAction::PrevTrack => keys::tap(&[keys::PREV_TRACK]),
        ButtonAction::VolumeMute => keys::tap(&[0xAD]),
        ButtonAction::Screenshot => keys::tap(&[0x5B, 0x10, 0x53]),
        ButtonAction::ShowApp => show(app),
        ButtonAction::BatteryStatus => {
            let live = core.device.state.lock().unwrap().live.clone();
            let text = match live.map(|l| l.status) {
                Some(s) if s.charging => "Headset is charging".to_string(),
                Some(s) => s.battery.map_or("Battery level unknown".into(), |b| format!("Battery {b}%")),
                None => "No battery report yet".into(),
            };
            notify(app, &text);
        }
        // Explorer opens the file with whatever Windows associates with it.
        ButtonAction::Run { path } => {
            if !std::path::Path::new(&path).is_file() {
                notify(app, &format!("Button file not found: {path}"));
            } else if let Err(e) = std::process::Command::new("explorer").arg(&path).spawn() {
                notify(app, &format!("Could not open file: {e}"));
            }
        }
        ButtonAction::Keys { keys: text } => match buttons::parse_keys(&text) {
            Ok(codes) => keys::tap(&codes),
            Err(e) => log::warn!("Button keys: {e}"),
        },
    }
}

fn tray_key(s: &Settings) -> (bool, String, Vec<String>) {
    (s.params.bypass, s.preset.clone(), s.presets.iter().map(|p| p.name.clone()).collect())
}

fn apply_preset(s: &mut Settings, name: &str) {
    if let Some(p) = s.presets.iter().find(|p| p.name == name) {
        let bypass = s.params.bypass;
        s.params = p.params.clone();
        s.params.bypass = bypass;
        s.preset = p.name.clone();
    }
}

fn next_preset(s: &mut Settings) {
    let i = s.presets.iter().position(|p| p.name == s.preset).map_or(0, |i| (i + 1) % s.presets.len());
    let name = s.presets[i].name.clone();
    s.default_preset = name.clone();
    apply_preset(s, &name);
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Snapshot {
    settings: Settings,
    device: device::DeviceState,
    engine: audio::EngineStatus,
    notice: Option<String>,
    mic_muted: bool,
    last_press: Option<Press>,
    autostart: bool,
    version: &'static str,
}

#[tauri::command]
fn snapshot(app: AppHandle, core: State<Core>) -> Snapshot {
    Snapshot {
        settings: core.settings.lock().unwrap().clone(),
        device: core.device.state.lock().unwrap().clone(),
        engine: core.engine.status.lock().unwrap().clone(),
        notice: core.notice.lock().unwrap().clone(),
        mic_muted: core.engine.shared.mic_muted.load(Relaxed),
        last_press: *core.last_press.lock().unwrap(),
        autostart: app.autolaunch().is_enabled().unwrap_or(false),
        version: env!("CARGO_PKG_VERSION"),
    }
}

#[tauri::command]
fn meters(window: tauri::WebviewWindow, core: State<Core>) -> Option<audio::Meters> {
    let visible = window.is_visible().unwrap_or(true) && !window.is_minimized().unwrap_or(false);
    visible.then(|| core.engine.meters())
}

#[tauri::command(async)]
fn devices() -> audio::Devices {
    audio::devices()
}

#[derive(Serialize)]
struct MixerApp { exe: String, role: Role, level: f32, volume: f32 }

#[tauri::command(async)]
fn mixer_apps(core: State<Core>) -> Result<Vec<MixerApp>, String> {
    let live = sessions::list()?;
    let s = core.settings.lock().unwrap();
    Ok(live.into_iter().map(|a| MixerApp {
        role: s.roles.get(&a.exe).copied().unwrap_or_else(|| mixer::default_role(&a.exe)),
        level: s.levels.get(&a.exe).or_else(|| s.baseline.get(&a.exe)).copied().unwrap_or(a.volume),
        volume: a.volume,
        exe: a.exe,
    }).collect())
}

#[tauri::command]
fn act(app: AppHandle, core: State<Core>, action: Action) -> Result<(), String> {
    let clean = |n: String| -> Result<String, String> {
        let n: String = n.trim().chars().take(40).collect();
        if n.is_empty() { Err("Enter a name".into()) } else { Ok(n) }
    };
    match action {
        Action::Params { params } => core.edit(&app, |s| s.params = params.sanitised()),
        Action::Preset { name } => core.edit(&app, |s| { apply_preset(s, &name); s.default_preset = name; }),
        Action::SavePreset { name } => {
            let name = clean(name)?;
            if core.settings.lock().unwrap().presets.iter().any(|p| p.builtin && p.name == name) {
                return Err("Built-in presets can't be overwritten; pick another name".into());
            }
            core.edit(&app, |s| {
                let apps = s.presets.iter().find(|p| p.name == name).map(|p| p.apps.clone()).unwrap_or_default();
                s.presets.retain(|p| p.name != name);
                let mut params = s.params.clone();
                params.bypass = false;
                s.presets.push(Preset { name: name.clone(), params, builtin: false, apps });
                s.preset = name.clone();
                s.default_preset = name;
            })
        }
        Action::DeletePreset { name } => core.edit(&app, |s| {
            s.presets.retain(|p| p.builtin || p.name != name);
            if s.preset == name { s.preset = "Flat".into(); }
            if s.default_preset == name { s.default_preset = "Flat".into(); }
        }),
        Action::PresetApps { name, apps } => core.edit(&app, |s| {
            let apps: Vec<String> = apps.iter().map(|a| a.trim().to_lowercase()).filter(|a| !a.is_empty()).collect();
            // One preset per executable.
            for p in &mut s.presets {
                if p.name == name { p.apps = apps.clone(); } else { p.apps.retain(|a| !apps.contains(a)); }
            }
        }),
        Action::Mic { params } => core.edit(&app, |s| s.mic = params),
        Action::MicProfile { name } => core.edit(&app, |s| {
            if let Some(p) = s.mic_profiles.iter().find(|p| p.name == name) { s.mic = p.params.clone(); }
        }),
        Action::SaveMicProfile { name } => {
            let name = clean(name)?;
            core.edit(&app, |s| {
                s.mic_profiles.retain(|p| p.name != name);
                let params = s.mic.clone();
                s.mic_profiles.push(MicProfile { name, params });
            })
        }
        Action::Routing { mut routing } => {
            if routing.engine_on && routing.source.is_none() {
                routing.source = audio::devices().outputs.into_iter().find(|n| n.to_lowercase().contains("cable input"));
            }
            core.edit(&app, |s| s.routing = routing)
        }
        Action::Role { exe, role } => core.edit(&app, |s| { s.roles.insert(exe, role); s.mixer_on = true; }),
        Action::Level { exe, level } => core.edit(&app, |s| { s.levels.insert(exe, level.clamp(0.0, 1.0)); s.mixer_on = true; }),
        Action::Prefs { mixer_on, balance, auto_switch, accent, close_to_tray, shortcuts, battery_alert } => {
            let shortcuts_changed = core.settings.lock().unwrap().shortcuts != shortcuts;
            core.edit(&app, |s| {
                // Moving the balance switches the mixer on by itself.
                s.mixer_on = mixer_on || (!s.mixer_on && balance != s.balance);
                s.balance = balance.min(80);
                s.auto_switch = auto_switch;
                s.accent = accent;
                s.close_to_tray = close_to_tray;
                s.shortcuts = shortcuts;
                if let Some(v) = battery_alert { s.battery_alert = v.min(90); }
            });
            if shortcuts_changed { register_shortcuts(&app, shortcuts); }
        }
        Action::Buttons { chat, game, swap } => {
            for a in [&chat, &game] {
                if let ButtonAction::Keys { keys } = a {
                    buttons::parse_keys(keys)?;
                }
                if let ButtonAction::Run { path } = a {
                    let p = std::path::Path::new(path);
                    if !p.is_absolute() || !p.is_file() { return Err("Choose a file that exists".into()); }
                }
            }
            core.edit(&app, |s| { s.button_chat = chat; s.button_game = game; s.swap_buttons = swap; });
        }
        Action::MicMute { muted } => {
            core.engine.shared.mic_muted.store(muted, Relaxed);
            let _ = app.emit("changed", ());
        }
    }
    Ok(())
}

#[tauri::command(async)]
fn pick_file(app: AppHandle) -> Option<String> {
    app.dialog().file().blocking_pick_file()?.into_path().ok().map(|p| p.to_string_lossy().into_owned())
}

#[tauri::command(async)]
fn test_button(app: AppHandle, core: State<Core>, chat: bool) {
    let (button, action) = {
        let s = core.settings.lock().unwrap();
        if chat { (Button::Chat, s.button_chat.clone()) } else { (Button::Game, s.button_game.clone()) }
    };
    run_action(&app, button, action);
}

#[tauri::command]
fn set_autostart(app: AppHandle, enabled: bool) -> Result<(), String> {
    let a = app.autolaunch();
    if enabled { a.enable() } else { a.disable() }.map_err(|e| e.to_string())?;
    let _ = app.emit("changed", ());
    Ok(())
}

#[tauri::command]
fn test_tone(core: State<Core>, channel: u8) -> Result<(), String> {
    let output = core.settings.lock().unwrap().routing.output.clone().ok_or("Choose your headset as the output first")?;
    core.engine.test_tone(output, channel);
    Ok(())
}

fn save_dialog(app: &AppHandle, name: &str, text: String) -> Result<(), String> {
    let Some(path) = app.dialog().file().set_file_name(name).blocking_save_file() else { return Ok(()) };
    fs::write(path.into_path().map_err(|e| e.to_string())?, text).map_err(|e| e.to_string())
}

#[tauri::command(async)]
fn export_presets(app: AppHandle, core: State<Core>) -> Result<(), String> {
    let text = core.settings.lock().unwrap().export_presets();
    if text.trim() == "[]" {
        return Err("No custom presets to export yet".into());
    }
    save_dialog(&app, "pulse3d-presets.json", text)
}

#[tauri::command(async)]
fn import_presets(app: AppHandle, core: State<Core>) -> Result<Option<usize>, String> {
    let Some(path) = app.dialog().file().add_filter("Presets", &["json"]).blocking_pick_file() else { return Ok(None) };
    let path = path.into_path().map_err(|e| e.to_string())?;
    if fs::metadata(&path).map_err(|e| e.to_string())?.len() > 1_000_000 {
        return Err("That file is too large to be a preset file".into());
    }
    let text = fs::read_to_string(path).map_err(|e| e.to_string())?;
    let mut result = Ok(0);
    core.edit(&app, |s| result = s.import_presets(&text));
    result.map(Some)
}

fn report(core: &Core) -> String {
    let dev = core.device.state.lock().unwrap().clone();
    let engine = core.engine.status.lock().unwrap().clone();
    let d = audio::devices();
    let reports: Vec<String> = core.device.log.lock().unwrap().iter().cloned().collect();
    let apps = sessions::list().map(|a| a.len().to_string()).unwrap_or_else(|e| e);
    format!(
        "PULSE 3D Control Center {}\n\nHID\n{}\n\nAudio engine\n{}\n\nPlayback devices\n{}\n\nRecording devices\n{}\n\nApps with audio sessions: {apps}\n\nRaw status reports (unix time, bytes)\n{}\n",
        env!("CARGO_PKG_VERSION"),
        serde_json::to_string_pretty(&dev).unwrap_or_default(),
        serde_json::to_string_pretty(&engine).unwrap_or_default(),
        d.outputs.join("\n"), d.inputs.join("\n"), reports.join("\n"),
    )
}

#[tauri::command(async)]
fn diagnostics(core: State<Core>) -> String {
    report(&core)
}

#[tauri::command(async)]
fn export_diagnostics(app: AppHandle, core: State<Core>) -> Result<(), String> {
    save_dialog(&app, "pulse3d-diagnostics.txt", report(&core))
}

/// Only fixed Windows locations and the VB-Audio download page can be opened.
#[tauri::command]
fn open_link(which: &str) -> Result<(), String> {
    let target = match which {
        "sound" => "ms-settings:sound",
        "cable" => "https://vb-audio.com/Cable/",
        "apo" => "https://sourceforge.net/projects/equalizerapo/",
        _ => return Err("Unknown link".into()),
    };
    std::process::Command::new("explorer").arg(target).spawn().map(|_| ()).map_err(|e| e.to_string())
}

fn shortcut_list() -> [Shortcut; 5] {
    let m = Some(Modifiers::CONTROL | Modifiers::ALT);
    [Code::KeyE, Code::KeyP, Code::KeyM, Code::PageDown, Code::PageUp].map(|c| Shortcut::new(m, c))
}

fn register_shortcuts(app: &AppHandle, on: bool) {
    let gs = app.global_shortcut();
    let _ = gs.unregister_all();
    if !on { return; }
    for s in shortcut_list() {
        if let Err(e) = gs.register(s) {
            log::warn!("Shortcut taken by another program: {e}");
        }
    }
}

fn on_shortcut(app: &AppHandle, shortcut: &Shortcut) {
    let core = app.state::<Core>();
    match shortcut_list().iter().position(|s| s == shortcut) {
        Some(0) => core.edit(app, |s| s.params.bypass = !s.params.bypass),
        Some(1) => core.edit(app, next_preset),
        Some(2) => { core.engine.shared.mic_muted.fetch_xor(true, Relaxed); let _ = app.emit("changed", ()); }
        Some(3) => core.edit(app, |s| s.balance = s.balance.saturating_sub(10)),
        Some(4) => core.edit(app, |s| s.balance = (s.balance + 10).min(80)),
        _ => {}
    }
}

fn show(app: &AppHandle) {
    if let Some(w) = app.get_webview_window("main") {
        let _ = w.unminimize();
        let _ = w.show();
        let _ = w.set_focus();
        let _ = app.emit("changed", ());
    }
}

fn build_tray_menu(app: &AppHandle) -> tauri::Result<()> {
    let Some(tray) = app.tray_by_id("tray") else { return Ok(()) };
    let settings = app.state::<Core>().settings.lock().unwrap().clone();
    let menu = Menu::new(app)?;
    menu.append(&MenuItem::with_id(app, "show", "Open Control Center", true, None::<&str>)?)?;
    let bypass = if settings.params.bypass { "Turn processing on" } else { "Bypass processing" };
    menu.append(&MenuItem::with_id(app, "bypass", bypass, true, None::<&str>)?)?;
    menu.append(&PredefinedMenuItem::separator(app)?)?;
    for p in &settings.presets {
        let label = if p.name == settings.preset { format!("• {}", p.name) } else { p.name.clone() };
        menu.append(&MenuItem::with_id(app, format!("preset:{}", p.name), label, true, None::<&str>)?)?;
    }
    menu.append(&PredefinedMenuItem::separator(app)?)?;
    menu.append(&MenuItem::with_id(app, "quit", "Quit", true, None::<&str>)?)?;
    tray.set_menu(Some(menu))
}

/// Apply the mixer plan once. `on` false restores whatever is still pending.
fn mix(core: &Core, on: bool) {
    let s = core.settings.lock().unwrap().clone();
    if !on && s.baseline.is_empty() {
        return;
    }
    let live = match sessions::list() {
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
    if let Err(e) = sessions::apply(&plan.set) {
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
fn point_windows(core: &Core, at_cable: bool) {
    let r = core.settings.lock().unwrap().routing.clone();
    let Some(cable) = r.source.filter(|n| n.to_lowercase().contains("cable")) else { return };
    let mut wanted: Vec<String> = if at_cable { vec![cable] } else { r.output.into_iter().collect() };
    // Headset unplugged: fall back to any real device rather than leave silence.
    if !at_cable {
        wanted.extend(audio::devices().outputs.into_iter().filter(|n| !n.to_lowercase().contains("cable")));
    }
    for name in wanted {
        match sessions::set_default(&name) {
            Ok(()) => return,
            Err(e) => log::warn!("Default device: {e}"),
        }
    }
}

/// Mixer enforcement, per-app preset switching and debounced saving.
fn worker(app: AppHandle, wake: mpsc::Receiver<()>) {
    // The sound settings in place before an automatic switch, unsaved edits included.
    let mut before: Option<(Params, String)> = None;
    let mut applied = String::new();
    let mut last_fg = String::new();
    // The threshold already announced, so each discharge warns once.
    let mut warned = None;
    let mut switched = false;
    loop {
        if wake.recv_timeout(Duration::from_millis(1500)).is_ok() {
            // Coalesce the burst a slider drag produces.
            thread::sleep(Duration::from_millis(120));
        }
        while wake.try_recv().is_ok() {}
        let core = app.state::<Core>();
        let (on, auto) = {
            let s = core.settings.lock().unwrap();
            (s.mixer_on, s.auto_switch)
        };
        let running = core.engine.status.lock().unwrap().output_running;
        if running != switched {
            switched = running;
            point_windows(&core, running);
        }
        mix(&core, on);
        let alert = core.settings.lock().unwrap().battery_alert;
        let live = core.device.state.lock().unwrap().live.clone();
        if let Some(st) = live.map(|l| l.status) {
            match st.battery {
                Some(b) if st.headset_on && alert > 0 && b <= alert => {
                    if warned != Some(alert) {
                        warned = Some(alert);
                        notify(&app, &format!("Battery low: {b}%. Time to charge."));
                        overlay::show(&app, "BATTERY LOW", &format!("{b}% · time to charge"));
                        alert::chime();
                    }
                }
                Some(b) if b > alert => warned = None,
                None if st.charging => warned = None,
                _ => {}
            }
        }
        if !auto {
            before = None;
            last_fg.clear();
        } else {
            // Our own window reports None, so editing a preset doesn't switch away from it.
            if let Some(exe) = sessions::foreground_exe() {
                if exe != last_fg {
                    last_fg = exe.clone();
                    let (target, current) = {
                        let s = core.settings.lock().unwrap();
                        (s.preset_for(&exe).map(|p| p.name.clone()), (s.params.clone(), s.preset.clone()))
                    };
                    match target {
                        Some(name) => {
                            before.get_or_insert(current);
                            applied.clone_from(&name);
                            core.edit(&app, |s| apply_preset(s, &name));
                        }
                        None => {
                            // A preset picked by hand since the switch wins.
                            if let Some((params, preset)) = before.take().filter(|_| current.1 == applied) {
                                core.edit(&app, |s| { s.params = params; s.preset = preset; });
                            }
                        }
                    }
                }
            }
        }
        core.save();
    }
}

fn init_log(dir: &std::path::Path) {
    let path = dir.join("app.log");
    if fs::metadata(&path).map_or(false, |m| m.len() > 1_000_000) {
        let _ = fs::rename(&path, dir.join("app.old.log"));
    }
    if let Ok(f) = fs::OpenOptions::new().create(true).append(true).open(path) {
        let _ = simplelog::WriteLogger::init(log::LevelFilter::Info, simplelog::Config::default(), f);
    }
    std::panic::set_hook(Box::new(|p| log::error!("{p}")));
}

fn main() {
    let app = tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _, _| show(app)))
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_autostart::init(tauri_plugin_autostart::MacosLauncher::LaunchAgent, Some(vec!["--hidden"])))
        .plugin(tauri_plugin_global_shortcut::Builder::new().with_handler(|app, s, e| {
            if e.state() == ShortcutState::Pressed { on_shortcut(app, s) }
        }).build())
        .setup(|app| {
            let handle = app.handle().clone();
            let dir = app.path().app_data_dir()?;
            fs::create_dir_all(&dir)?;
            init_log(&dir);
            log::info!("Starting {}", env!("CARGO_PKG_VERSION"));
            let (mut settings, warning) = Settings::load(&dir.join("settings.json"));
            // First run: point at the headset and a virtual cable if Windows has them.
            let d = audio::devices();
            let pick = |list: &[String], keys: &[&str]| list.iter().find(|n| keys.iter().any(|k| n.to_lowercase().contains(k))).cloned();
            let r = &mut settings.routing;
            const HEADSET: [&str; 3] = ["wireless stereo headset", "pulse 3d", "wireless headset"];
            if r.output.is_none() { r.output = pick(&d.outputs, &HEADSET); }
            if r.mic.is_none() { r.mic = pick(&d.inputs, &HEADSET); }
            if r.source.is_none() { r.source = pick(&d.outputs, &["cable input"]); }

            let h = handle.clone();
            let engine = audio::Engine::start(move || { let _ = h.emit("changed", ()); });
            engine.set_params(engine_params(&settings.params));
            engine.set_mic(settings.mic.clone());
            engine.route(settings.routing.clone());

            let (on_report, on_change) = (handle.clone(), handle.clone());
            let previous = std::cell::Cell::new(None);
            let device = device::Monitor::start(dir.join("last-status.json"), move |st| {
                let Some(core) = on_report.try_state::<Core>() else { return };
                let swap = core.settings.lock().unwrap().swap_buttons;
                if buttons::pressed(st.event, swap).is_none() {
                    let balance = core.settings.lock().unwrap().balance;
                    overlay::headset(&on_report, st, balance);
                }
                let Some(button) = buttons::pressed(st.event, swap) else { return };
                // The same report twice within 120 ms is one press.
                let now = std::time::Instant::now();
                let repeat = previous.replace(Some((st, now))).is_some_and(|(old, at)| old == st && now.duration_since(at) < Duration::from_millis(120));
                if !repeat {
                    button_pressed(&on_report, button);
                    let balance = core.settings.lock().unwrap().balance;
                    overlay::headset(&on_report, st, balance);
                }
            }, move || { let _ = on_change.emit("changed", ()); });

            let (tx, rx) = mpsc::channel();
            let shortcuts = settings.shortcuts;
            app.manage(Core { settings: Mutex::new(settings), engine, device, dir, notice: Mutex::new(warning), dirty: AtomicBool::new(true), wake: Mutex::new(tx), last_press: Mutex::new(None) });

            TrayIconBuilder::with_id("tray")
                .icon(app.default_window_icon().cloned().ok_or("missing icon")?)
                .tooltip("PULSE 3D Control Center")
                .show_menu_on_left_click(false)
                .on_tray_icon_event(|tray, e| {
                    if let TrayIconEvent::Click { button: MouseButton::Left, button_state: MouseButtonState::Up, .. } = e { show(tray.app_handle()) }
                })
                .on_menu_event(|app, e| {
                    let core = app.state::<Core>();
                    match e.id().as_ref() {
                        "show" => show(app),
                        "quit" => app.exit(0),
                        "bypass" => core.edit(app, |s| s.params.bypass = !s.params.bypass),
                        id => if let Some(name) = id.strip_prefix("preset:") {
                            core.edit(app, |s| { apply_preset(s, name); s.default_preset = name.into(); });
                        }
                    }
                })
                .build(app)?;
            if let Err(e) = overlay::create(&handle) { log::warn!("Overlay: {e}"); }
            build_tray_menu(&handle)?;
            register_shortcuts(&handle, shortcuts);
            thread::spawn(move || worker(handle, rx));
            if !std::env::args().any(|a| a == "--hidden") {
                show(app.handle());
            }
            Ok(())
        })
        .on_window_event(|w, e| {
            if let ("main", WindowEvent::CloseRequested { api, .. }) = (w.label(), e) {
                if w.state::<Core>().settings.lock().unwrap().close_to_tray {
                    api.prevent_close();
                    let _ = w.hide();
                } else {
                    w.app_handle().exit(0);
                }
            }
        })
        .invoke_handler(tauri::generate_handler![snapshot, meters, devices, mixer_apps, act, set_autostart, test_tone, export_presets, import_presets, diagnostics, export_diagnostics, open_link, pick_file, test_button, apo_active])
        .build(tauri::generate_context!());
    match app {
        Ok(app) => app.run(|app, e| {
            if let tauri::RunEvent::Exit = e {
                if let Some(core) = app.try_state::<Core>() {
                    mix(&core, false);
                    if core.engine.status.lock().unwrap().output_running {
                        point_windows(&core, false);
                    }
                    core.dirty.store(true, Relaxed);
                    core.save();
                }
            }
        }),
        Err(e) => {
            log::error!("Startup failed: {e}");
            eprintln!("Startup failed: {e}");
        }
    }
}
