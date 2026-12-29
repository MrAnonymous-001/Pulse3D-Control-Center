//! Click-through banner that never takes focus. Its window stays open; CSS hides the card.
use p3d_core::protocol::{Event, Status};
use std::sync::Mutex;
use std::time::{Duration, Instant};
use tauri::{AppHandle, Manager, PhysicalPosition, WebviewUrl, WebviewWindowBuilder};

static LAST: Mutex<Option<(Status, Instant)>> = Mutex::new(None);

pub fn create(app: &AppHandle) -> tauri::Result<()> {
    let w = WebviewWindowBuilder::new(app, "overlay", WebviewUrl::App("overlay.html".into()))
        .title("PULSE 3D overlay").inner_size(380.0, 100.0).decorations(false).transparent(true)
        .always_on_top(true).skip_taskbar(true).focused(false).resizable(false).shadow(false).build()?;
    w.set_ignore_cursor_events(true)?;
    if let Some(m) = w.primary_monitor()? {
        let x = m.position().x + (m.size().width as i32 - w.outer_size()?.width as i32) / 2;
        w.set_position(PhysicalPosition::new(x, m.position().y + m.size().height as i32 / 20))?;
    }
    Ok(())
}

pub fn show(app: &AppHandle, title: &str, detail: &str) {
    if let Some(w) = app.get_webview_window("overlay") {
        let _ = w.set_always_on_top(true);
        let args = serde_json::json!([title, detail]);
        let _ = w.eval(&format!("show(...{args})"));
    }
}

/// Every headset button except volume.
pub fn headset(app: &AppHandle, st: Status, balance: u8) {
    let mut last = LAST.lock().unwrap();
    if last.replace((st, Instant::now())).is_some_and(|(old, at)| old == st && at.elapsed() < Duration::from_millis(120)) {
        return;
    }
    let (game, chat) = p3d_core::mixer::gains(balance);
    let mix = format!("Game {:.0}%  ·  Chat {:.0}%", game * 100.0, chat * 100.0);
    match st.event {
        Event::GameButton => show(app, "GAME", &mix),
        Event::ChatButton => show(app, "CHAT", &mix),
        Event::MuteButton => show(app, "MICROPHONE", if st.mic_muted { "Muted" } else { "Live" }),
        Event::LinkUp => show(app, "HEADSET", "Connected"),
        Event::PowerOff => show(app, "HEADSET", "Powered off"),
        _ => {}
    }
}
