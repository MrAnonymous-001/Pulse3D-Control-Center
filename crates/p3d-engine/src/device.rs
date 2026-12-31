//! Read-only HID listener. Deliberately contains no write or feature-report calls.
use hidapi::{HidApi, HidDevice};
use p3d_core::protocol::{self, Status};
use serde::{Deserialize, Serialize};
use std::{
    collections::VecDeque,
    fs,
    path::PathBuf,
    sync::{Arc, Mutex},
    thread,
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct HidInterface {
    pub usage_page: u16,
    pub usage: u16,
    pub interface_number: i32,
    pub product: String,
    pub manufacturer: String,
    pub release: u16,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Seen {
    pub status: Status,
    /// Unix seconds.
    pub at: u64,
}

#[derive(Debug, Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DeviceState {
    pub dongle: bool,
    pub listening: bool,
    /// Report received since the dongle was last plugged in.
    pub live: Option<Seen>,
    /// Saved from an earlier session; shown as old information only.
    pub last: Option<Seen>,
    /// True after charging until the headset re-links: the estimate reads high.
    pub battery_settling: bool,
    pub interfaces: Vec<HidInterface>,
    pub error: Option<String>,
}

pub struct Monitor {
    pub state: Arc<Mutex<DeviceState>>,
    pub log: Arc<Mutex<VecDeque<String>>>,
}

fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

fn scan(api: &HidApi) -> Vec<HidInterface> {
    api.device_list()
        .filter(|d| d.vendor_id() == protocol::VENDOR_ID && d.product_id() == protocol::PRODUCT_ID)
        .map(|d| HidInterface {
            usage_page: d.usage_page(),
            usage: d.usage(),
            interface_number: d.interface_number(),
            product: d.product_string().unwrap_or("").into(),
            manufacturer: d.manufacturer_string().unwrap_or("").into(),
            release: d.release_number(),
        })
        .collect()
}

fn open(api: &HidApi) -> Option<Result<HidDevice, String>> {
    let info = api.device_list().find(|d| {
        d.vendor_id() == protocol::VENDOR_ID
            && d.product_id() == protocol::PRODUCT_ID
            && d.usage_page() == protocol::STATUS_USAGE_PAGE
            && d.usage() == protocol::STATUS_USAGE
    })?;
    Some(info.open_device(api).map_err(|e| e.to_string()))
}

impl Monitor {
    pub fn start(
        cache: PathBuf,
        on_report: impl Fn(Status) + Send + 'static,
        on_change: impl Fn() + Send + 'static,
    ) -> Self {
        let last = fs::read_to_string(&cache)
            .ok()
            .and_then(|s| serde_json::from_str::<Seen>(&s).ok());
        let state = Arc::new(Mutex::new(DeviceState {
            last,
            ..Default::default()
        }));
        let log = Arc::new(Mutex::new(VecDeque::new()));
        let (st, lg) = (state.clone(), log.clone());
        thread::spawn(move || run(st, lg, cache, on_report, on_change));
        Self { state, log }
    }
}

fn run(
    state: Arc<Mutex<DeviceState>>,
    log: Arc<Mutex<VecDeque<String>>>,
    cache: PathBuf,
    on_report: impl Fn(Status),
    on_change: impl Fn(),
) {
    let mut api = loop {
        match HidApi::new() {
            Ok(a) => break a,
            Err(e) => {
                state.lock().unwrap().error = Some(format!("HID unavailable: {e}"));
                thread::sleep(Duration::from_secs(5));
            }
        }
    };
    let mut device: Option<HidDevice> = None;
    let mut scanned: Option<Instant> = None;
    loop {
        if scanned.is_none_or(|t| t.elapsed() > Duration::from_secs(2)) {
            scanned = Some(Instant::now());
            if let Err(e) = api.refresh_devices() {
                log::warn!("HID refresh failed: {e}");
            }
            let interfaces = scan(&api);
            let present = !interfaces.is_empty();
            let mut s = state.lock().unwrap();
            let changed = s.dongle != present;
            s.dongle = present;
            s.interfaces = interfaces;
            if !present {
                device = None;
                s.listening = false;
                s.live = None;
                s.error = None;
            } else if device.is_none() {
                match open(&api) {
                    Some(Ok(d)) => {
                        device = Some(d);
                        s.listening = true;
                        s.error = None;
                        log::info!("Listening to status collection");
                    }
                    Some(Err(e)) => s.error = Some(format!("Could not open the status interface: {e}")),
                    None => s.error = Some("Dongle found, but it has no status collection (usage page FF01).".into()),
                }
            }
            drop(s);
            if changed {
                log::info!("Dongle {}", if present { "connected" } else { "removed" });
                on_change();
            }
        }
        let Some(d) = device.as_ref() else {
            thread::sleep(Duration::from_millis(500));
            continue;
        };
        let mut buf = [0u8; 64];
        match d.read_timeout(&mut buf, 500) {
            Ok(0) => {}
            Ok(n) => {
                let hex: Vec<String> = buf[..n].iter().map(|b| format!("{b:02X}")).collect();
                {
                    let mut l = log.lock().unwrap();
                    l.push_back(format!("{} {}", now(), hex.join(" ")));
                    while l.len() > 500 {
                        l.pop_front();
                    }
                }
                let Some(status) = protocol::parse(&buf[..n]) else {
                    continue;
                };
                let seen = Seen { status, at: now() };
                {
                    let mut s = state.lock().unwrap();
                    if status.charging {
                        s.battery_settling = true;
                    } else if status.event == protocol::Event::LinkUp {
                        s.battery_settling = false;
                    }
                    s.live = Some(seen);
                    s.last = Some(seen);
                }
                if let Ok(json) = serde_json::to_vec(&seen) {
                    let _ = fs::write(&cache, json);
                }
                on_report(status);
                on_change();
            }
            Err(e) => {
                log::warn!("HID read failed, will reconnect: {e}");
                device = None;
                let mut s = state.lock().unwrap();
                s.listening = false;
                s.live = None;
                drop(s);
                scanned = None;
                thread::sleep(Duration::from_millis(500));
                on_change();
            }
        }
    }
}
