//! Equalising through Equalizer APO, if installed: it works inside Windows' own audio
//! path, so no virtual cable or default-device change is needed.
use p3d_core::dsp::Params;
use std::fmt::Write;
use std::path::PathBuf;

pub fn dir() -> Option<PathBuf> {
    let d = PathBuf::from(std::env::var_os("ProgramFiles")?)
        .join("EqualizerAPO")
        .join("config");
    d.join("config.txt").is_file().then_some(d)
}

fn render(p: &Params) -> String {
    let mut out = String::from("# Written by PULSE 3D Control Center\n");
    if p.bypass {
        return out;
    }
    let boost = p.eq.iter().fold(p.bass.max(p.treble), |a, &b| a.max(b)).max(0.0);
    let _ = writeln!(out, "Preamp: {:.1} dB", p.preamp - if p.limiter { boost } else { 0.0 });
    for (f, g) in [31.0, 62.0, 125.0, 250.0, 500.0, 1000.0, 2000.0, 4000.0, 8000.0, 16000.0]
        .iter()
        .zip(p.eq)
    {
        let _ = writeln!(out, "Filter: ON PK Fc {f} Hz Gain {g:.1} dB Q 1.41");
    }
    let _ = writeln!(out, "Filter: ON LSC Fc 105 Hz Gain {:.1} dB Q 0.7", p.bass);
    let _ = writeln!(out, "Filter: ON HSC Fc 8000 Hz Gain {:.1} dB Q 0.7", p.treble);
    out
}

/// True when Equalizer APO has the current settings.
pub fn write(p: &Params) -> bool {
    let Some(d) = dir() else { return false };
    let run = || -> std::io::Result<()> {
        let (file, text) = (d.join("pulse3d.txt"), render(p));
        if std::fs::read_to_string(&file).ok().as_deref() != Some(&text) {
            std::fs::write(&file, text)?;
        }
        let main = d.join("config.txt");
        let current = String::from_utf8_lossy(&std::fs::read(&main)?).into_owned();
        if !current.contains("Include: pulse3d.txt") {
            std::fs::write(&main, format!("{current}\r\nDevice: all\r\nInclude: pulse3d.txt\r\n"))?;
        }
        Ok(())
    };
    run().map_err(|e| log::warn!("Equalizer APO: {e}")).is_ok()
}
