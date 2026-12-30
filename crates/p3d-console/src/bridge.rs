//! The one QObject the QML interface talks to.
//!
//! Requests run one at a time on their own thread, in the order they were made, so a
//! slow device scan never freezes the window. Answers come back through `replied`.
use core::pin::Pin;
use cxx_qt::{CxxQtThread, CxxQtType, Threading};
use cxx_qt_lib::{QList, QString, QUrl};
use p3d_daemon::{Event, Service};
use serde_json::Value;
use std::sync::{mpsc, Arc, Mutex};

pub enum Message {
    Call { id: i32, method: String, params: String },
    Event(Event),
}

/// What `main` prepares for the object QML creates.
pub struct Host {
    pub service: Arc<Service>,
    pub inbox: mpsc::Receiver<Message>,
    pub outbox: mpsc::Sender<Message>,
    /// Where UI automation saves its pictures; empty in normal use.
    pub smoke_dir: String,
}

static HOST: Mutex<Option<Host>> = Mutex::new(None);

pub fn attach(host: Host) {
    *HOST.lock().unwrap() = Some(host);
}

#[cxx_qt::bridge]
pub mod qobject {
    unsafe extern "C++" {
        include!("cxx-qt-lib/qstring.h");
        type QString = cxx_qt_lib::QString;
        include!("cxx-qt-lib/qurl.h");
        type QUrl = cxx_qt_lib::QUrl;
        include!("cxx-qt-lib/qlist.h");
        type QList_f32 = cxx_qt_lib::QList<f32>;
    }

    extern "RustQt" {
        #[qobject]
        #[qml_element]
        #[qml_singleton]
        #[qproperty(QString, snapshot)]
        type Backend = super::BackendRust;

        /// Queue a request and return the id `replied` will carry.
        #[qinvokable]
        fn call(self: Pin<&mut Backend>, method: &QString, params: &QString) -> i32;

        #[qinvokable]
        #[cxx_name = "pollMeters"]
        fn poll_meters(self: Pin<&mut Backend>);

        #[qinvokable]
        #[cxx_name = "localPath"]
        fn local_path(self: &Backend, url: &QUrl) -> QString;

        #[qinvokable]
        #[cxx_name = "smokeDir"]
        fn smoke_dir(self: &Backend) -> QString;

        #[qsignal]
        fn replied(self: Pin<&mut Backend>, id: i32, ok: bool, payload: QString);

        #[qsignal]
        fn banner(self: Pin<&mut Backend>, title: QString, detail: QString);

        #[qsignal]
        fn notification(self: Pin<&mut Backend>, body: QString);

        #[qsignal]
        #[cxx_name = "showRequested"]
        fn show_requested(self: Pin<&mut Backend>);

        #[qsignal]
        fn meters(
            self: Pin<&mut Backend>,
            spectrum: QList_f32,
            output: f32,
            mic: f32,
            buffered: f32,
            underruns: f64,
        );
    }

    impl cxx_qt::Threading for Backend {}
    impl cxx_qt::Initialize for Backend {}
}

#[derive(Default)]
pub struct BackendRust {
    snapshot: QString,
    service: Option<Arc<Service>>,
    outbox: Option<mpsc::Sender<Message>>,
    smoke_dir: String,
    last_id: i32,
}

fn snapshot_text(service: &Service) -> Option<String> {
    service.dispatch("snapshot", &Value::Null).ok().map(|v| v.to_string())
}

fn pump(service: &Service, inbox: &mpsc::Receiver<Message>, ui: &CxxQtThread<qobject::Backend>) {
    // A failed `queue` only happens while the window is being torn down.
    while let Ok(first) = inbox.recv() {
        let mut changed = false;
        let mut next = Some(first);
        while let Some(message) = next {
            let _ = match message {
                Message::Call { id, method, params } => {
                    let params = serde_json::from_str(&params).unwrap_or(Value::Null);
                    let (ok, payload) = match service.dispatch(&method, &params) {
                        Ok(v) => (true, v.to_string()),
                        Err(e) => (false, e),
                    };
                    changed |= method == "snapshot";
                    ui.queue(move |b| b.replied(id, ok, QString::from(&payload)))
                }
                Message::Event(Event::Changed) => {
                    changed = true;
                    Ok(())
                }
                Message::Event(Event::Banner { title, detail }) => {
                    ui.queue(move |b| b.banner(QString::from(&title), QString::from(&detail)))
                }
                Message::Event(Event::Notify { body }) => ui.queue(move |b| b.notification(QString::from(&body))),
                Message::Event(Event::Show) => ui.queue(|b| b.show_requested()),
            };
            next = inbox.try_recv().ok();
        }
        // One snapshot for the whole burst.
        if let Some(text) = changed.then(|| snapshot_text(service)).flatten() {
            let _ = ui.queue(move |b| b.set_snapshot(QString::from(&text)));
        }
    }
}

impl cxx_qt::Initialize for qobject::Backend {
    fn initialize(mut self: Pin<&mut Self>) {
        let Some(host) = HOST.lock().unwrap().take() else {
            return;
        };
        // Filled before the first frame, so the window never opens empty.
        if let Some(text) = snapshot_text(&host.service) {
            self.as_mut().set_snapshot(QString::from(&text));
        }
        let ui = self.qt_thread();
        let service = host.service.clone();
        std::thread::spawn(move || pump(&service, &host.inbox, &ui));
        let mut rust = self.rust_mut();
        rust.service = Some(host.service);
        rust.outbox = Some(host.outbox);
        rust.smoke_dir = host.smoke_dir;
    }
}

impl qobject::Backend {
    fn call(self: Pin<&mut Self>, method: &QString, params: &QString) -> i32 {
        let mut rust = self.rust_mut();
        rust.last_id = rust.last_id.wrapping_add(1);
        let id = rust.last_id;
        if let Some(outbox) = &rust.outbox {
            let _ = outbox.send(Message::Call {
                id,
                method: method.to_string(),
                params: params.to_string(),
            });
        }
        id
    }

    fn poll_meters(self: Pin<&mut Self>) {
        let Some(m) = self.service.as_ref().map(|s| s.meters()) else {
            return;
        };
        let mut spectrum = QList::<f32>::default();
        for value in m.spectrum {
            spectrum.append(value);
        }
        self.meters(spectrum, m.out_peak, m.mic_peak, m.buffered_ms, m.underruns as f64);
    }

    fn local_path(&self, url: &QUrl) -> QString {
        url.to_local_file().unwrap_or_default()
    }

    fn smoke_dir(&self) -> QString {
        QString::from(&self.smoke_dir)
    }
}
