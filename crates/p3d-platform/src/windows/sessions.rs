// The undocumented COM interface keeps its Windows method name.
#![allow(non_snake_case)]
//! Per-application volume through the Windows audio session API.
use std::collections::BTreeMap;
use windows::core::{Interface, PWSTR};
use windows::Win32::Foundation::CloseHandle;
use windows::Win32::Media::Audio::*;
use windows::Win32::System::Com::{CoCreateInstance, CoInitializeEx, CLSCTX_ALL, COINIT_MULTITHREADED};
use windows::Win32::System::Threading::{
    OpenProcess, QueryFullProcessImageNameW, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION,
};
use windows::Win32::UI::WindowsAndMessaging::{GetForegroundWindow, GetWindowThreadProcessId};

use crate::App;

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
        String::from_utf16_lossy(&buf[..len as usize])
            .rsplit('\\')
            .next()
            .map(|s| s.to_lowercase())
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
            let Ok(manager) = list
                .Item(i)
                .and_then(|d| d.Activate::<IAudioSessionManager2>(CLSCTX_ALL, None))
            else {
                continue;
            };
            let Ok(sessions) = manager.GetSessionEnumerator() else {
                continue;
            };
            for j in 0..sessions.GetCount().unwrap_or(0) {
                let Ok(control) = sessions.GetSession(j) else { continue };
                let Ok(c2) = control.cast::<IAudioSessionControl2>() else {
                    continue;
                };
                let Some(exe) = c2.GetProcessId().ok().and_then(exe_name) else {
                    continue;
                };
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

// Windows has no public call for changing the default device; this is the long-used private one.
#[windows::core::interface("f8679f50-850a-41cf-9c72-430f290290c8")]
unsafe trait IPolicyConfig: windows::core::IUnknown {
    fn m0(&self);
    fn m1(&self);
    fn m2(&self);
    fn m3(&self);
    fn m4(&self);
    fn m5(&self);
    fn m6(&self);
    fn m7(&self);
    fn m8(&self);
    fn m9(&self);
    fn SetDefaultEndpoint(&self, id: windows::core::PCWSTR, role: i32) -> windows::core::HRESULT;
}

/// Make the named playback device the Windows default for every role.
pub fn set_default(name: &str) -> Result<(), String> {
    use windows::Win32::Devices::FunctionDiscovery::PKEY_Device_FriendlyName;
    use windows::Win32::System::Com::STGM_READ;
    const POLICY: windows::core::GUID = windows::core::GUID::from_u128(0x870af99c_171d_4f9e_af0d_e63df40c2bc9);
    let run = || -> windows::core::Result<bool> {
        unsafe {
            let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
            let devices: IMMDeviceEnumerator = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)?;
            let list = devices.EnumAudioEndpoints(eRender, DEVICE_STATE_ACTIVE)?;
            for i in 0..list.GetCount()? {
                let d = list.Item(i)?;
                if d.OpenPropertyStore(STGM_READ)?
                    .GetValue(&PKEY_Device_FriendlyName)?
                    .to_string()
                    != name
                {
                    continue;
                }
                let id = d.GetId()?;
                let policy: IPolicyConfig = CoCreateInstance(&POLICY, None, CLSCTX_ALL)?;
                for role in 0..3 {
                    policy.SetDefaultEndpoint(windows::core::PCWSTR(id.0), role).ok()?;
                }
                windows::Win32::System::Com::CoTaskMemFree(Some(id.0 as _));
                return Ok(true);
            }
            Ok(false)
        }
    };
    match run() {
        Ok(true) => Ok(()),
        Ok(false) => Err(format!("{name} is not connected")),
        Err(e) => Err(e.to_string()),
    }
}
