//! Linux backend built on the standard desktop tools: `pactl` (PulseAudio and
//! PipeWire), `xdotool` (X11 only), `paplay` and `xdg-open`.
use crate::App;
use std::{collections::BTreeMap, fs, path::PathBuf, process::Command};

mod parse;
use parse::{keysym, parse_inputs};

fn run(cmd: &str, args: &[&str]) -> Result<String, String> {
    let out = Command::new(cmd)
        .args(args)
        .env("LC_ALL", "C")
        .output()
        .map_err(|e| format!("{cmd}: {e}"))?;
    if !out.status.success() {
        return Err(format!("{cmd} failed: {}", String::from_utf8_lossy(&out.stderr).trim()));
    }
    Ok(String::from_utf8_lossy(&out.stdout).into_owned())
}

fn home(var: &str, fallback: &str) -> PathBuf {
    std::env::var_os(var)
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(std::env::var_os("HOME").unwrap_or_default()).join(fallback))
}

/// Only Windows has anything to prepare before using audio.
pub fn keep_com_alive() {}

pub fn default_data_dir() -> PathBuf {
    home("XDG_CONFIG_HOME", ".config").join("pulse3d-control")
}

fn inputs() -> Result<Vec<parse::Input>, String> {
    Ok(parse_inputs(&run("pactl", &["list", "sink-inputs"])?))
}

pub fn list() -> Result<Vec<App>, String> {
    let mut apps = BTreeMap::new();
    for i in inputs()? {
        apps.entry(i.exe).or_insert(i.volume);
    }
    Ok(apps.into_iter().map(|(exe, volume)| App { exe, volume }).collect())
}

pub fn apply(targets: &BTreeMap<String, f32>) -> Result<(), String> {
    for i in inputs()? {
        if let Some(want) = targets.get(&i.exe).filter(|w| (**w - i.volume).abs() > 0.006) {
            let percent = format!("{:.0}%", want.clamp(0.0, 1.0) * 100.0);
            run("pactl", &["set-sink-input-volume", &i.index.to_string(), &percent])?;
        }
    }
    Ok(())
}

/// `name` may be a sink name or its description.
pub fn set_default(name: &str) -> Result<(), String> {
    run("pactl", &["set-default-sink", name]).map(drop)
}

pub fn foreground_exe() -> Option<String> {
    let pid: u32 = run("xdotool", &["getactivewindow", "getwindowpid"])
        .ok()?
        .trim()
        .parse()
        .ok()?;
    // Our own window doesn't count, so editing a preset doesn't switch away from it.
    if pid == std::process::id() {
        return None;
    }
    // The `exe` link gives the full name; `comm` is cut at 15 characters.
    let name = fs::read_link(format!("/proc/{pid}/exe"))
        .ok()
        .and_then(|p| Some(p.file_name()?.to_string_lossy().into_owned()))
        .or_else(|| fs::read_to_string(format!("/proc/{pid}/comm")).ok())?;
    Some(name.trim().to_lowercase())
}

pub fn tap(codes: &[u16]) {
    let combo: Vec<String> = codes.iter().filter_map(|c| keysym(*c)).collect();
    if let Err(e) = run("xdotool", &["key", &combo.join("+")]) {
        log::warn!("Key press: {e}");
    }
}

pub fn chime() {
    std::thread::spawn(|| run("paplay", &["/usr/share/sounds/freedesktop/stereo/dialog-warning.oga"]));
}

pub fn open(target: &str) -> std::io::Result<()> {
    Command::new("xdg-open").arg(target).spawn().map(drop)
}

fn autostart_file() -> PathBuf {
    home("XDG_CONFIG_HOME", ".config").join("autostart/pulse3d-control.desktop")
}

pub fn autostart_enabled() -> bool {
    autostart_file().is_file()
}

pub fn set_autostart(on: bool, command: &str) -> Result<(), String> {
    let file = autostart_file();
    let done = if on {
        fs::create_dir_all(file.parent().unwrap_or(&file)).and_then(|()| {
            fs::write(
                &file,
                format!("[Desktop Entry]\nType=Application\nName=PULSE 3D Control Center\nExec={command}\n"),
            )
        })
    } else if file.exists() {
        fs::remove_file(&file)
    } else {
        Ok(())
    };
    done.map_err(|e| e.to_string())
}

/// Global shortcuts are not implemented on Linux; bind them in the desktop environment.
pub fn hotkeys(_enabled: impl Fn() -> bool + Send + 'static, _on_press: impl Fn(usize) + Send + 'static) {}
