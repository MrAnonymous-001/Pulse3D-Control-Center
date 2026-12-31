//! The service through its request table, with a private settings folder per test.
use p3d_daemon::{Event, Service, StartError};
use serde_json::{json, Value};
use std::{
    fs,
    path::PathBuf,
    sync::{mpsc, Mutex},
};

struct Scratch(PathBuf);

impl Scratch {
    fn new(name: &str) -> Self {
        let dir = std::env::temp_dir().join(format!("p3d-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        Self(dir)
    }

    fn file(&self, name: &str) -> String {
        self.0.join(name).to_string_lossy().into_owned()
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn start(dir: &Scratch) -> (Service, mpsc::Receiver<Event>) {
    let (tx, rx) = mpsc::channel();
    let tx = Mutex::new(tx);
    let service = Service::start(dir.0.clone(), move |e| {
        let _ = tx.lock().unwrap().send(e);
    })
    .unwrap();
    (service, rx)
}

fn act(service: &Service, action: Value) -> Result<Value, String> {
    service.dispatch("act", &json!({ "action": action }))
}

fn settings(service: &Service) -> Value {
    service.dispatch("snapshot", &Value::Null).unwrap()["settings"].clone()
}

fn preset_names(service: &Service) -> Vec<String> {
    settings(service)["presets"]
        .as_array()
        .unwrap()
        .iter()
        .map(|p| p["name"].as_str().unwrap().to_string())
        .collect()
}

#[test]
fn a_second_copy_is_refused() {
    let dir = Scratch::new("lock");
    let (_first, _rx) = start(&dir);
    assert!(matches!(
        Service::start(dir.0.clone(), |_| {}),
        Err(StartError::AlreadyRunning)
    ));
}

#[test]
fn actions_change_the_snapshot_and_announce_it() {
    let dir = Scratch::new("changed");
    let (service, events) = start(&dir);
    act(&service, json!({"type": "preset", "name": "Movie"})).unwrap();
    assert_eq!(settings(&service)["preset"], "Movie");
    assert!(events.try_iter().any(|e| e == Event::Changed));
}

#[test]
fn a_fresh_start_reports_no_adapter() {
    let dir = Scratch::new("fresh");
    let (service, _rx) = start(&dir);
    let snapshot = service.dispatch("snapshot", &Value::Null).unwrap();
    assert_eq!(snapshot["os"], std::env::consts::OS);
    assert_eq!(snapshot["version"], env!("CARGO_PKG_VERSION"));
    assert_eq!(snapshot["lastPress"], Value::Null);
    if snapshot["device"]["dongle"] == false {
        assert_eq!(snapshot["headset"]["title"], "USB adapter not found");
        assert_eq!(snapshot["headset"]["battery"], "—");
    }
}

#[test]
fn settings_survive_a_restart() {
    let dir = Scratch::new("restart");
    {
        let (service, _rx) = start(&dir);
        act(&service, json!({"type": "savePreset", "name": "  Kept "})).unwrap();
        service.shutdown();
    }
    let (service, _rx) = start(&dir);
    assert!(preset_names(&service).contains(&"Kept".to_string()));
    assert_eq!(settings(&service)["preset"], "Kept");
}

#[test]
fn refused_names_change_nothing() {
    let dir = Scratch::new("names");
    let (service, _rx) = start(&dir);
    let before = settings(&service);
    assert!(act(&service, json!({"type": "savePreset", "name": "Flat"})).is_err());
    assert!(act(&service, json!({"type": "savePreset", "name": "   "})).is_err());
    assert!(act(&service, json!({"type": "saveMicProfile", "name": ""})).is_err());
    assert_eq!(settings(&service), before);
}

#[test]
fn presets_export_and_import_through_files() {
    let dir = Scratch::new("files");
    let (service, _rx) = start(&dir);
    let path = dir.file("presets.json");
    let export = json!({ "path": path });
    let err = service.dispatch("export_presets_to", &export).unwrap_err();
    assert_eq!(err, "No custom presets to export yet");

    act(&service, json!({"type": "savePreset", "name": "Mine"})).unwrap();
    service.dispatch("export_presets_to", &export).unwrap();
    act(&service, json!({"type": "deletePreset", "name": "Mine"})).unwrap();
    assert_eq!(service.dispatch("import_presets_from", &export).unwrap(), 1);
    assert!(preset_names(&service).contains(&"Mine".to_string()));
}

#[test]
fn bad_preset_files_are_refused() {
    let dir = Scratch::new("badfile");
    let (service, _rx) = start(&dir);
    let before = settings(&service);
    let path = dir.file("bad.json");
    let request = json!({ "path": path });
    fs::write(&path, "not json").unwrap();
    assert!(service.dispatch("import_presets_from", &request).is_err());
    fs::write(&path, " ".repeat(1_000_001)).unwrap();
    let err = service.dispatch("import_presets_from", &request).unwrap_err();
    assert_eq!(err, "That file is too large to be a preset file");
    let missing = json!({ "path": dir.file("missing.json") });
    assert!(service.dispatch("import_presets_from", &missing).is_err());
    assert_eq!(settings(&service), before);
}

#[test]
fn button_choices_are_validated() {
    let dir = Scratch::new("buttons");
    let (service, _rx) = start(&dir);
    let buttons = |game: Value| json!({"type": "buttons", "chat": {"kind": "bypass"}, "game": game, "swap": true});
    assert!(act(&service, buttons(json!({"kind": "keys", "keys": "Ctrl"}))).is_err());
    assert!(act(&service, buttons(json!({"kind": "run", "path": "relative.exe"}))).is_err());
    assert!(act(&service, buttons(json!({"kind": "run", "path": dir.file("absent")}))).is_err());
    act(&service, buttons(json!({"kind": "keys", "keys": "Ctrl+Shift+M"}))).unwrap();
    assert_eq!(settings(&service)["swapButtons"], true);
}

#[test]
fn test_button_runs_the_assigned_action() {
    let dir = Scratch::new("press");
    let (service, events) = start(&dir);
    act(
        &service,
        json!({"type": "buttons", "chat": {"kind": "bypass"}, "game": {"kind": "nextPreset"}, "swap": false}),
    )
    .unwrap();
    service.dispatch("test_button", &json!({"chat": true})).unwrap();
    assert_eq!(settings(&service)["params"]["bypass"], true);
    service.dispatch("test_button", &json!({"chat": false})).unwrap();
    assert_eq!(settings(&service)["preset"], "Gaming");

    act(
        &service,
        json!({"type": "buttons", "chat": {"kind": "showApp"}, "game": {"kind": "batteryStatus"}, "swap": false}),
    )
    .unwrap();
    service.dispatch("test_button", &json!({"chat": true})).unwrap();
    service.dispatch("test_button", &json!({"chat": false})).unwrap();
    let seen: Vec<Event> = events.try_iter().collect();
    assert!(seen.contains(&Event::Show));
    assert!(seen.contains(&Event::Notify {
        body: "No battery report yet".into()
    }));
}

#[test]
fn mic_mute_and_preferences() {
    let dir = Scratch::new("prefs");
    let (service, _rx) = start(&dir);
    act(&service, json!({"type": "micMute", "muted": true})).unwrap();
    assert_eq!(service.dispatch("snapshot", &Value::Null).unwrap()["micMuted"], true);
    act(
        &service,
        json!({"type": "prefs", "mixerOn": false, "balance": 200, "autoSwitch": false,
               "accent": "#21d4a3", "closeToTray": false, "shortcuts": false, "batteryAlert": 250}),
    )
    .unwrap();
    let s = settings(&service);
    assert_eq!(
        (&s["balance"], &s["batteryAlert"], &s["mixerOn"]),
        (&json!(80), &json!(90), &json!(true))
    );
    assert_eq!(s["accent"], "#21d4a3");
}

#[test]
fn errors_are_reported_not_ignored() {
    let dir = Scratch::new("errors");
    let (service, _rx) = start(&dir);
    assert!(service.dispatch("nope", &Value::Null).is_err());
    assert!(service.dispatch("open_link", &json!({"which": "file:///etc"})).is_err());
    assert!(service.dispatch("act", &json!({"action": {"type": "format"}})).is_err());
    assert!(service.dispatch("test_tone", &json!({"channel": "left"})).is_err());
}

#[test]
fn meters_and_diagnostics_work_without_hardware() {
    let dir = Scratch::new("diag");
    let (service, _rx) = start(&dir);
    let meters = service.meters();
    assert_eq!(meters.spectrum.len(), 48);
    let report = service.dispatch("diagnostics", &Value::Null).unwrap();
    assert!(report.as_str().unwrap().starts_with("PULSE 3D Control Center"));
    let path = dir.file("report.txt");
    service
        .dispatch("export_diagnostics", &json!({ "path": path }))
        .unwrap();
    assert!(fs::read_to_string(path).unwrap().contains("Audio engine"));
}

#[test]
fn devices_can_be_listed_after_the_first_thread_exits() {
    // On Windows this crashed with an access violation: see `keep_com_alive`.
    for i in 0..3 {
        std::thread::spawn(move || {
            let dir = Scratch::new(&format!("threads{i}"));
            let (service, _rx) = start(&dir);
            service.dispatch("devices", &Value::Null).unwrap();
        })
        .join()
        .unwrap();
    }
}
