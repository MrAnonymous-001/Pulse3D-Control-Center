//! Per-application volume through the Windows audio session API.
use serde::Serialize;
use std::collections::BTreeMap;
use windows::core::{Interface, PWSTR};
use windows::Win32::Foundation::CloseHandle;
use windows::Win32::Media::Audio::*;
use windows::Win32::System::Com::{CoCreateInstance, CoInitializeEx, CLSCTX_ALL, COINIT_MULTITHREADED};
use windows::Win32::System::Threading::{OpenProcess, QueryFullProcessImageNameW, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION};
use windows::Win32::UI::WindowsAndMessaging::{GetForegroundWindow, GetWindowThreadProcessId};

#[derive(Debug, Clone, Serialize)]
pub struct App {
    pub exe: String,
    pub volume: f32,
}

fn exe_name(pid: u32) -> Option<String> {
    if pid == 0 || pid == std::process::id() {
        return None;
    }
    unsafe {
        let h = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid).ok()?;
        let mut buf = [0u16; 1024];
        let mut len = buf.len() as u32;
        let ok = QueryFullProcessImageNameW(h, PROCESS_NAME_WIN32, PWSTR(buf.as_mut_ptr()), &mut len);
        let _ = CloseHandle(h);
        ok.ok()?;
        String::from_utf16_lossy(&buf[..len as usize]).rsplit('\\').next().map(|s| s.to_lowercase())
    }
}

pub fn foreground_exe() -> Option<String> {
    unsafe {
        let mut pid = 0;
        GetWindowThreadProcessId(GetForegroundWindow(), Some(&mut pid));
        exe_name(pid)
    }
}

fn each_session(mut f: impl FnMut(String, &ISimpleAudioVolume)) -> windows::core::Result<()> {
    unsafe {
        // Harmless if this thread is already initialised.
        let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
        let devices: IMMDeviceEnumerator = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)?;
        let list = devices.EnumAudioEndpoints(eRender, DEVICE_STATE_ACTIVE)?;
        for i in 0..list.GetCount()? {
            // A device can vanish mid-enumeration; skip it rather than fail the lot.
            let Ok(manager) = list.Item(i).and_then(|d| d.Activate::<IAudioSessionManager2>(CLSCTX_ALL, None)) else { continue };
            let Ok(sessions) = manager.GetSessionEnumerator() else { continue };
            for j in 0..sessions.GetCount().unwrap_or(0) {
                let Ok(control) = sessions.GetSession(j) else { continue };
                let Ok(c2) = control.cast::<IAudioSessionControl2>() else { continue };
                let Some(exe) = c2.GetProcessId().ok().and_then(exe_name) else { continue };
                if let Ok(volume) = control.cast::<ISimpleAudioVolume>() {
                    f(exe, &volume);
                }
            }
        }
    }
    Ok(())
}

pub fn list() -> Result<Vec<App>, String> {
    let mut apps = BTreeMap::new();
    each_session(|exe, v| {
        let volume = unsafe { v.GetMasterVolume() }.unwrap_or(1.0);
        apps.entry(exe).or_insert(volume);
    })
    .map_err(|e| e.to_string())?;
    Ok(apps.into_iter().map(|(exe, volume)| App { exe, volume }).collect())
}

/// Set the volume of every session belonging to an executable named in `targets`.
pub fn apply(targets: &BTreeMap<String, f32>) -> Result<(), String> {
    each_session(|exe, v| {
        if let Some(want) = targets.get(&exe) {
            unsafe {
                if v.GetMasterVolume().map_or(true, |now| (now - want).abs() > 0.004) {
                    if let Err(e) = v.SetMasterVolume(want.clamp(0.0, 1.0), std::ptr::null()) {
                        log::warn!("Volume for {exe}: {e}");
                    }
                }
            }
        }
    })
    .map_err(|e| e.to_string())
}
