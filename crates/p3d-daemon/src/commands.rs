//! The request table shared by the desktop app and the headless daemon. See `docs/ipc.md`.
use crate::controller::{self, Core};
use p3d_core::{action::Action, buttons::Button};
use p3d_engine::audio;
use p3d_platform as platform;
use serde_json::{json, Value};
use std::fs;

const IMPORT_LIMIT: u64 = 1_000_000;

fn field<T: serde::de::DeserializeOwned>(params: &Value, name: &str) -> Result<T, String> {
    serde_json::from_value(params[name].clone()).map_err(|e| format!("{name}: {e}"))
}

fn write_file(path: &str, text: &str) -> Result<Value, String> {
    fs::write(path, text).map_err(|e| e.to_string())?;
    Ok(Value::Null)
}

fn user_presets(core: &Core) -> Result<String, String> {
    let s = core.settings.lock().unwrap();
    if s.presets.iter().all(|p| p.builtin) {
        return Err("No custom presets to export yet".into());
    }
    Ok(s.export_presets())
}

fn import(core: &Core, text: &str) -> Result<Value, String> {
    // Parsed against a copy first, so a bad file changes nothing.
    core.settings.lock().unwrap().clone().import_presets(text)?;
    Ok(json!(core.edit(|s| s.import_presets(text))?))
}

/// The command line that starts the program again, hidden.
fn launch_command() -> Result<String, String> {
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    Ok(format!("\"{}\" --hidden", exe.display()))
}

pub fn handle(core: &Core, method: &str, p: &Value) -> Result<Value, String> {
    Ok(match method {
        "snapshot" => core.snapshot(),
        "meters" => json!(core.engine.meters()),
        "devices" => json!(audio::devices()),
        "mixer_apps" => json!(controller::mixer_apps(core)?),
        "act" => {
            let action: Action = field(p, "action")?;
            controller::act(core, action)?;
            Value::Null
        }
        "test_tone" => json!(core.test_tone(field(p, "channel")?)?),
        "test_button" => {
            let button = if field(p, "chat")? { Button::Chat } else { Button::Game };
            controller::run_action(core, button, core.button_action(button));
            Value::Null
        }
        "set_autostart" => {
            let enabled: bool = field(p, "enabled")?;
            platform::set_autostart(enabled, &launch_command()?)?;
            core.autostart.store(enabled, std::sync::atomic::Ordering::Relaxed);
            core.emit(crate::Event::Changed);
            Value::Null
        }
        "export_presets" => json!(user_presets(core)?),
        "export_presets_to" => write_file(&field::<String>(p, "path")?, &user_presets(core)?)?,
        "import_presets" => import(core, &field::<String>(p, "text")?)?,
        "import_presets_from" => {
            let path: String = field(p, "path")?;
            if fs::metadata(&path).map_err(|e| e.to_string())?.len() > IMPORT_LIMIT {
                return Err("That file is too large to be a preset file".into());
            }
            import(core, &fs::read_to_string(path).map_err(|e| e.to_string())?)?
        }
        "diagnostics" => json!(controller::report(core)),
        "export_diagnostics" => write_file(&field::<String>(p, "path")?, &controller::report(core))?,
        // Only fixed locations and the two download pages can be opened.
        "open_link" => {
            let target = match field::<String>(p, "which")?.as_str() {
                "sound" => "sound",
                "cable" => "https://vb-audio.com/Cable/",
                "apo" => "https://sourceforge.net/projects/equalizerapo/",
                _ => return Err("Unknown link".into()),
            };
            platform::open(target).map_err(|e| e.to_string())?;
            Value::Null
        }
        _ => return Err(format!("Unknown method {method}")),
    })
}
