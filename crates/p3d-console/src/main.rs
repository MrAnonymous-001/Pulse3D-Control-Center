//! Desktop app: the QML interface over the headset service.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod bridge;
mod instance;

use bridge::{Host, Message};
use cxx_qt_lib::{QQmlApplicationEngine, QString, QUrl};
use cxx_qt_lib_extras::QApplication;
use p3d_daemon::{data_dir, Event, Service, StartError};
use std::sync::{
    atomic::{AtomicBool, Ordering::Relaxed},
    mpsc, Arc,
};

const APP_NAME: &str = "PULSE 3D Control Center";
const ENTRY: &str = "qrc:/ui/qml/Main.qml";

fn run(service: Arc<Service>, outbox: mpsc::Sender<Message>, inbox: mpsc::Receiver<Message>) -> i32 {
    // The interface draws its own controls, so the neutral style is the right base.
    std::env::set_var("QT_QUICK_CONTROLS_STYLE", "Basic");
    cxx_qt::init_crate!(cxx_qt_lib);
    cxx_qt::init_qml_module!("com.pulse3d.backend");

    // A widgets application, because Linux tray icons need one.
    let mut app = QApplication::new();
    if let Some(mut app) = app.as_mut() {
        app.as_mut().set_application_name(&QString::from(APP_NAME));
    }
    bridge::attach(Host {
        service,
        inbox,
        outbox,
        smoke_dir: std::env::var("P3D_UI_SMOKE").unwrap_or_default(),
    });

    let failed = Arc::new(AtomicBool::new(false));
    let mut engine = QQmlApplicationEngine::new();
    if let Some(mut engine) = engine.as_mut() {
        let flag = failed.clone();
        engine
            .as_mut()
            .on_object_creation_failed(move |_, _| flag.store(true, Relaxed))
            .release();
        engine.load(&QUrl::from(ENTRY));
    }
    if failed.load(Relaxed) {
        eprintln!("The interface could not be loaded");
        return 1;
    }
    app.as_mut().map_or(1, |app| app.exec())
}

fn main() -> std::process::ExitCode {
    let hidden = std::env::args().any(|a| a == "--hidden");
    let dir = data_dir();
    let (outbox, inbox) = mpsc::channel();

    let events = outbox.clone();
    let service = match Service::start(dir.clone(), move |e| {
        let _ = events.send(Message::Event(e));
    }) {
        Ok(service) => Arc::new(service),
        Err(StartError::AlreadyRunning) => {
            // A sign-in launch that finds a copy running has nothing to add.
            if !hidden && !instance::ask_to_show(&dir) {
                eprintln!("{}", StartError::AlreadyRunning);
            }
            return std::process::ExitCode::SUCCESS;
        }
        Err(e) => {
            eprintln!("{e}");
            return std::process::ExitCode::FAILURE;
        }
    };
    let events = outbox.clone();
    if let Err(e) = instance::listen(&dir, move || {
        let _ = events.send(Message::Event(Event::Show));
    }) {
        eprintln!("A second launch won't bring this window forward: {e}");
    }

    let code = run(service.clone(), outbox, inbox);
    // Give other programs their volume back before the process ends.
    service.shutdown();
    std::process::ExitCode::from(code.clamp(0, 255) as u8)
}
