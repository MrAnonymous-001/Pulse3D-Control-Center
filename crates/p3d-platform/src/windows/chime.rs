//! The battery chime: three falling bell notes, generated rather than shipped as a file.
use windows::core::PCWSTR;
use windows::Win32::Media::Audio::{PlaySoundW, SND_MEMORY, SND_SYNC};

pub fn chime() {
    std::thread::spawn(|| {
        const RATE: u32 = 44_100;
        let mut pcm = Vec::<u8>::new();
        for (note, secs) in [(1318.5f32, 0.14f32), (987.8, 0.14), (659.3, 0.45)] {
            for i in 0..(RATE as f32 * secs) as u32 {
                let t = i as f32 / RATE as f32;
                let env = (t * 200.0).min(1.0) * (1.0 - t / secs);
                let x =
                    (std::f32::consts::TAU * note * t).sin() + 0.35 * (std::f32::consts::TAU * note * 2.76 * t).sin();
                pcm.extend_from_slice(&((x * env * 9000.0) as i16).to_le_bytes());
            }
        }
        let mut wav = b"RIFF".to_vec();
        wav.extend((36 + pcm.len() as u32).to_le_bytes());
        wav.extend(b"WAVEfmt ");
        for v in [16u32, 0x0001_0001, RATE, RATE * 2, 0x0010_0002] {
            wav.extend(v.to_le_bytes());
        }
        wav.extend(b"data");
        wav.extend((pcm.len() as u32).to_le_bytes());
        wav.extend(pcm);
        // SAFETY: SND_SYNC keeps `wav` alive until Windows has finished reading it.
        unsafe {
            let _ = PlaySoundW(PCWSTR(wav.as_ptr().cast()), None, SND_MEMORY | SND_SYNC);
        }
    });
}
