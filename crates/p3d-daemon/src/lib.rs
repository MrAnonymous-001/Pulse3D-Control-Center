//! The service that owns the headset, audio engine and settings. The desktop app embeds
//! it; the `p3d-daemon` binary exposes it over stdin and stdout for automation.
mod apo;
mod commands;
mod controller;
mod event;
pub mod ipc;

pub use event::Event;

use controller::{Core, Sink};
use p3d_core::{buttons, protocol::Status, settings::Settings, summary};
use p3d_engine::{audio, device};
use p3d_platform as platform;
use serde_json::Value;
use std::cell::Cell;
use std::sync::{mpsc, Arc, OnceLock, Weak};
use std::{
    fmt, fs, io,
    path::{Path, PathBuf},
    time::{Duration, Instant},
};

pub use p3d_engine::audio::Meters;
pub use p3d_platform::data_dir;

const HEADSET_NAMES: [&str; 3] = ["wireless stereo headset", "pulse 3d", "wireless headset"];

#[derive(Debug)]
pub enum StartError {
    /// Another copy owns this settings folder.
    AlreadyRunning,
    Io(io::Error),
}

impl fmt::Display for StartError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::AlreadyRunning => write!(f, "PULSE 3D Control Center is already running"),
            Self::Io(e) => write!(f, "Could not start: {e}"),
        }
    }
}

impl std::error::Error for StartError {}

impl From<io::Error> for StartError {
    fn from(e: io::Error) -> Self {
        Self::Io(e)
    }
}

pub struct Service {
    core: Arc<Core>,
    /// Held until exit: two copies would fight over volumes and settings.
    _lock: fs::File,
}

fn init_log(dir: &Path) {
    let path = dir.join("app.log");
    if fs::metadata(&path).is_ok_and(|m| m.len() > 1_000_000) {
        let _ = fs::rename(&path, dir.join("app.old.log"));
    }
    if let Ok(f) = fs::OpenOptions::new().create(true).append(true).open(path) {
        // Fails only if a logger already exists, which is fine.
        let _ = simplelog::WriteLogger::init(log::LevelFilter::Info, simplelog::Config::default(), f);
    }
    // Once per process, and on top of the default hook so test failures still print their reason.
    static HOOK: std::sync::Once = std::sync::Once::new();
    HOOK.call_once(|| {
        let default = std::panic::take_hook();
        std::panic::set_hook(Box::new(move |p| {
            log::error!("{p}");
            default(p);
        }));
    });
}

/// First run: point at the headset and a virtual cable if the system has them.
fn choose_devices(settings: &mut Settings) {
    let d = audio::devices();
    let pick = |list: &[String], keys: &[&str]| {
        list.iter()
            .find(|n| keys.iter().any(|k| n.to_lowercase().contains(k)))
            .cloned()
    };
    let r = &mut settings.routing;
    r.output = r.output.take().or_else(|| pick(&d.outputs, &HEADSET_NAMES));
    r.mic = r.mic.take().or_else(|| pick(&d.inputs, &HEADSET_NAMES));
    r.source = r.source.take().or_else(|| pick(&d.outputs, &["cable input"]));
}

fn start_monitor(cache: PathBuf, core: Arc<OnceLock<Weak<Core>>>, sink: Arc<Sink>) -> device::Monitor {
    let previous = Cell::new(None);
    let on_report = move |status: Status| {
        let Some(core) = core.get().and_then(Weak::upgrade) else {
            return;
        };
        // The same report twice within 120 ms is one press.
        let now = Instant::now();
        if previous
            .replace(Some((status, now)))
            .is_some_and(|(old, at)| old == status && now.duration_since(at) < Duration::from_millis(120))
        {
            return;
        }
        let swap = core.settings.lock().unwrap().swap_buttons;
        if let Some(button) = buttons::pressed(status.event, swap) {
            controller::button_pressed(&core, button);
        }
        let balance = core.settings.lock().unwrap().balance;
        if let Some((title, detail)) = summary::banner(status, balance) {
            core.emit(Event::Banner {
                title: title.into(),
                detail,
            });
        }
    };
    device::Monitor::start(cache, on_report, move || sink(Event::Changed))
}

impl Service {
    /// `sink` is called from service threads and must not block.
    pub fn start(dir: PathBuf, sink: impl Fn(Event) + Send + Sync + 'static) -> Result<Self, StartError> {
        fs::create_dir_all(&dir)?;
        let lock = fs::File::create(dir.join("daemon.lock"))?;
        lock.try_lock().map_err(|_| StartError::AlreadyRunning)?;
        init_log(&dir);
        // Must come before anything lists or opens an audio device.
        platform::keep_com_alive();

        let (mut settings, warning) = Settings::load(&dir.join("settings.json"));
        choose_devices(&mut settings);

        let sink: Arc<Sink> = Arc::new(Box::new(sink));
        let on_engine = sink.clone();
        let engine = audio::Engine::start(move || on_engine(Event::Changed));
        engine.set_params(controller::engine_params(&settings.params));
        engine.set_mic(settings.mic.clone());
        engine.route(settings.routing.clone());

        let shared: Arc<OnceLock<Weak<Core>>> = Arc::default();
        let monitor = start_monitor(dir.join("last-status.json"), shared.clone(), sink.clone());

        let (tx, rx) = mpsc::channel();
        let core = Arc::new(Core::new(settings, engine, monitor, dir, warning, tx, sink));
        let _ = shared.set(Arc::downgrade(&core));
        let worker = core.clone();
        std::thread::spawn(move || controller::worker(worker, rx));
        let (enabled, press) = (core.clone(), core.clone());
        platform::hotkeys(
            move || enabled.settings.lock().unwrap().shortcuts,
            move |i| press.shortcut(i),
        );
        log::info!("Service {} ready", env!("CARGO_PKG_VERSION"));
        Ok(Self { core, _lock: lock })
    }

    /// Run one request. See `docs/ipc.md` for the method table.
    pub fn dispatch(&self, method: &str, params: &Value) -> Result<Value, String> {
        commands::handle(&self.core, method, params)
    }

    pub fn meters(&self) -> Meters {
        self.core.engine.meters()
    }

    /// Restore other programs' volumes, the default device and save.
    pub fn shutdown(&self) {
        self.core.shutdown();
    }
}
