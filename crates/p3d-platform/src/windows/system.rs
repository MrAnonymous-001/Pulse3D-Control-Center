use std::{os::windows::process::CommandExt, path::PathBuf, process::Command, time::Duration};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    RegisterHotKey, UnregisterHotKey, MOD_ALT, MOD_CONTROL, MOD_NOREPEAT,
};
use windows::Win32::UI::WindowsAndMessaging::{PeekMessageW, MSG, PM_REMOVE, WM_HOTKEY};

const RUN_KEY: &str = r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run";
// The name earlier releases registered, so an existing entry is recognised.
const NAME: &str = "PULSE 3D Control Center";
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

pub fn default_data_dir() -> PathBuf {
    // The same folder earlier releases used, so settings carry over.
    PathBuf::from(std::env::var_os("APPDATA").unwrap_or_default()).join("local.pulse3d.control")
}

pub fn open(target: &str) -> std::io::Result<()> {
    let target = if target == "sound" { "ms-settings:sound" } else { target };
    Command::new("explorer").arg(target).spawn().map(drop)
}

fn reg(args: &[&str]) -> std::io::Result<bool> {
    let out = Command::new("reg")
        .args(args)
        .creation_flags(CREATE_NO_WINDOW)
        .output()?;
    Ok(out.status.success())
}

pub fn autostart_enabled() -> bool {
    reg(&["query", RUN_KEY, "/v", NAME]).unwrap_or(false)
}

/// `command` is the full command line to run at sign-in.
pub fn set_autostart(on: bool, command: &str) -> Result<(), String> {
    let done = if on {
        reg(&["add", RUN_KEY, "/v", NAME, "/d", command, "/f"])
    } else {
        reg(&["delete", RUN_KEY, "/v", NAME, "/f"])
    };
    match done {
        Ok(true) => Ok(()),
        _ => Err("Could not change the startup entry".into()),
    }
}

/// Ctrl+Alt+E, P, M, PageDown, PageUp. `on_press` receives the index.
pub fn hotkeys(enabled: impl Fn() -> bool + Send + 'static, on_press: impl Fn(usize) + Send + 'static) {
    std::thread::spawn(move || {
        let mut registered = false;
        loop {
            let want = enabled();
            if want != registered {
                for (id, key) in [0x45u32, 0x50, 0x4D, 0x22, 0x21].into_iter().enumerate() {
                    // SAFETY: hotkeys belong to this thread, which also reads their messages.
                    unsafe {
                        if want {
                            if let Err(e) = RegisterHotKey(None, id as i32, MOD_CONTROL | MOD_ALT | MOD_NOREPEAT, key) {
                                log::warn!("Shortcut taken by another program: {e}");
                            }
                        } else {
                            let _ = UnregisterHotKey(None, id as i32);
                        }
                    }
                }
                registered = want;
            }
            let mut msg = MSG::default();
            // SAFETY: `msg` is a valid out-pointer for the duration of the call.
            while unsafe { PeekMessageW(&mut msg, None, 0, 0, PM_REMOVE) }.as_bool() {
                if msg.message == WM_HOTKEY {
                    on_press(msg.wParam.0);
                }
            }
            std::thread::sleep(Duration::from_millis(50));
        }
    });
}
