//! WASAPI shared-mode engine (through cpal). One thread owns every stream and
//! rebuilds them when the configuration or the devices change.
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{Device, SampleFormat, Stream, StreamConfig};
use p3d_core::{
    dsp,
    mic::{self, MicChain, MicParams},
    resample::DriftResampler,
    settings::Routing,
    spectrum,
};
use rtrb::{Consumer, Producer, RingBuffer};
use serde::Serialize;
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering::Relaxed};
use std::sync::{mpsc, Arc, Mutex};
use std::{thread, time::Duration};

#[derive(Default)]
pub struct Shared {
    params: Mutex<dsp::Params>,
    params_version: AtomicU64,
    mic: Mutex<MicParams>,
    mic_version: AtomicU64,
    pub mic_muted: AtomicBool,
    scope: Mutex<Vec<f32>>,
    out_rate: AtomicU32,
    out_peak: AtomicU32,
    mic_peak: AtomicU32,
    buffered_us: AtomicU32,
    underruns: AtomicU64,
    failed: AtomicBool,
}

#[derive(Debug, Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EngineStatus {
    pub output_running: bool,
    pub mic_running: bool,
    pub output_error: Option<String>,
    pub mic_error: Option<String>,
    pub detail: Vec<String>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Meters {
    pub spectrum: Vec<f32>,
    pub out_peak: f32,
    pub mic_peak: f32,
    pub buffered_ms: f32,
    pub underruns: u64,
}

#[derive(Debug, Serialize)]
pub struct Devices {
    pub outputs: Vec<String>,
    pub inputs: Vec<String>,
}

enum Command {
    Route(Routing),
    Tone(String, u8),
}

pub struct Engine {
    pub shared: Arc<Shared>,
    pub status: Arc<Mutex<EngineStatus>>,
    tx: mpsc::Sender<Command>,
}

pub fn devices() -> Devices {
    let host = cpal::default_host();
    let names = |it: Result<cpal::OutputDevices<cpal::Devices>, cpal::DevicesError>| -> Vec<String> {
        it.map(|d| d.filter_map(|d| d.name().ok()).collect())
            .unwrap_or_default()
    };
    Devices {
        outputs: names(host.output_devices()),
        inputs: names(host.input_devices()),
    }
}

fn find(name: &str, input: bool) -> Result<Device, String> {
    let host = cpal::default_host();
    let mut list = if input {
        host.input_devices()
    } else {
        host.output_devices()
    }
    .map_err(|e| e.to_string())?;
    list.find(|d| d.name().is_ok_and(|n| n == name))
        .ok_or_else(|| format!("Waiting for \"{name}\""))
}

impl Engine {
    pub fn start(on_change: impl Fn() + Send + 'static) -> Self {
        let shared = Arc::new(Shared::default());
        let status = Arc::new(Mutex::new(EngineStatus::default()));
        let (tx, rx) = mpsc::channel();
        let (sh, st) = (shared.clone(), status.clone());
        thread::spawn(move || run(rx, sh, st, on_change));
        Self { shared, status, tx }
    }
    pub fn set_params(&self, p: dsp::Params) {
        *self.shared.params.lock().unwrap() = p;
        self.shared.params_version.fetch_add(1, Relaxed);
    }
    pub fn set_mic(&self, p: MicParams) {
        *self.shared.mic.lock().unwrap() = p;
        self.shared.mic_version.fetch_add(1, Relaxed);
    }
    pub fn route(&self, r: Routing) {
        let _ = self.tx.send(Command::Route(r));
    }
    pub fn test_tone(&self, output: String, channel: u8) {
        let _ = self.tx.send(Command::Tone(output, channel));
    }
    pub fn meters(&self) -> Meters {
        let s = &self.shared;
        let take = |a: &AtomicU32| f32::from_bits(a.swap(0, Relaxed));
        let samples = s.scope.lock().unwrap().clone();
        Meters {
            spectrum: spectrum::bars(&samples, s.out_rate.load(Relaxed).max(8000) as f32),
            out_peak: take(&s.out_peak),
            mic_peak: take(&s.mic_peak),
            buffered_ms: s.buffered_us.load(Relaxed) as f32 / 1000.0,
            underruns: s.underruns.load(Relaxed),
        }
    }
}

fn run(rx: mpsc::Receiver<Command>, shared: Arc<Shared>, status: Arc<Mutex<EngineStatus>>, on_change: impl Fn()) {
    let mut routing = Routing::default();
    let mut output: Vec<Stream> = Vec::new();
    let mut mic_streams: Vec<Stream> = Vec::new();
    let mut tone: Option<(Stream, std::time::Instant)> = None;
    loop {
        let mut rebuild = false;
        match rx.recv_timeout(Duration::from_millis(1000)) {
            Ok(Command::Route(r)) => {
                rebuild = r != routing;
                routing = r;
            }
            Ok(Command::Tone(name, ch)) => match find(&name, false).and_then(|d| tone_stream(&d, ch)) {
                Ok(s) => tone = Some((s, std::time::Instant::now())),
                Err(e) => log::warn!("Test tone failed: {e}"),
            },
            Err(mpsc::RecvTimeoutError::Timeout) => {}
            Err(mpsc::RecvTimeoutError::Disconnected) => return,
        }
        if tone
            .as_ref()
            .is_some_and(|(_, t)| t.elapsed() > Duration::from_millis(900))
        {
            tone = None;
        }
        if shared.failed.swap(false, Relaxed) {
            log::warn!("An audio stream failed (device removed?); rebuilding");
            rebuild = true;
        }
        if rebuild {
            output.clear();
            mic_streams.clear();
            shared.scope.lock().unwrap().clear();
            shared.buffered_us.store(0, Relaxed);
        }
        let want_out = routing.engine_on;
        let want_mic = routing.mic_on;
        let mut st = status.lock().unwrap().clone();
        if rebuild {
            st = EngineStatus::default();
        }
        let before = (
            st.output_running,
            st.mic_running,
            st.output_error.clone(),
            st.mic_error.clone(),
        );
        // Retried every second until the device appears.
        if want_out && output.is_empty() {
            match start_output(&routing, &shared) {
                Ok((s, d)) => {
                    output = s;
                    st.output_error = None;
                    st.detail.retain(|x| !x.starts_with("Playback"));
                    st.detail.push(d);
                }
                Err(e) => st.output_error = Some(e),
            }
        }
        if want_mic && mic_streams.is_empty() {
            match start_mic(&routing, &shared) {
                Ok((s, d)) => {
                    mic_streams = s;
                    st.mic_error = None;
                    st.detail.retain(|x| !x.starts_with("Microphone"));
                    st.detail.push(d);
                }
                Err(e) => st.mic_error = Some(e),
            }
        }
        st.output_running = !output.is_empty();
        st.mic_running = !mic_streams.is_empty();
        let changed = rebuild
            || before
                != (
                    st.output_running,
                    st.mic_running,
                    st.output_error.clone(),
                    st.mic_error.clone(),
                );
        *status.lock().unwrap() = st;
        if changed {
            on_change();
        }
    }
}

fn config(d: &Device, input: bool) -> Result<StreamConfig, String> {
    let c = if input {
        d.default_input_config()
    } else {
        d.default_output_config()
    }
    .map_err(|e| e.to_string())?;
    if c.sample_format() != SampleFormat::F32 {
        return Err(format!("Unsupported shared-mode format {:?}", c.sample_format()));
    }
    Ok(c.config())
}

fn on_error(shared: &Arc<Shared>) -> impl FnMut(cpal::StreamError) + Send + 'static {
    let s = shared.clone();
    move |e| {
        log::error!("Audio stream error: {e}");
        s.failed.store(true, Relaxed);
    }
}

/// Pulls from a ring through a drift-correcting resampler, priming to `target` first.
struct Feed {
    rx: Consumer<f32>,
    rs: DriftResampler,
    ch: usize,
    floor: usize,
    target: usize,
    ratio: f64,
    primed: bool,
}

impl Feed {
    fn new(rx: Consumer<f32>, in_rate: u32, out_rate: u32, ch: usize) -> Self {
        // 20 ms of input: two shared-mode periods.
        let floor = (in_rate as usize / 40) * ch;
        Self {
            rx,
            rs: DriftResampler::new(in_rate, out_rate),
            ch,
            floor,
            target: floor,
            ratio: in_rate as f64 / out_rate as f64,
            primed: false,
        }
    }
    /// Call once per callback before reading frames; returns the fill error.
    fn prepare(&mut self, out_frames: usize) -> f64 {
        // Some devices ask for more than 20 ms at once; hold at least 1.5 callbacks.
        let need = (out_frames as f64 * self.ratio * 1.5) as usize * self.ch;
        self.target = self.floor.max(need).min(self.rx.buffer().capacity() / 6);
        let mut have = self.rx.slots();
        if have > self.target * 5 {
            // Fell far behind (stall or resume): drop whole frames to regain low latency.
            let drop = (have - self.target) / self.ch * self.ch;
            if let Ok(c) = self.rx.read_chunk(drop) {
                c.commit_all();
            }
            have -= drop;
        }
        if !self.primed && have >= self.target {
            self.primed = true;
        }
        (have as f64 - self.target as f64) / self.target as f64
    }
    /// A real dropout: hold more from now on, up to 80 ms.
    fn widen(&mut self, in_rate: u32) {
        self.floor = (self.floor + in_rate as usize / 100 * self.ch).min(in_rate as usize * 2 / 25 * self.ch);
    }
    #[inline]
    fn frame(&mut self, out: &mut [f32], err: f64) -> bool {
        if !self.primed {
            return false;
        }
        let (rx, ch) = (&mut self.rx, self.ch);
        let ok = self.rs.frame(out, err, |f| {
            if rx.slots() < ch {
                return false;
            }
            for i in 0..ch {
                let v = rx.pop().unwrap_or(0.0);
                if i < f.len() {
                    f[i] = v;
                }
            }
            true
        });
        if !ok {
            self.primed = false;
        }
        ok
    }
}

fn push_frames(tx: &mut Producer<f32>, data: &[f32], ch: usize) {
    // Whole frames only, so channels can never rotate.
    let n = data.len().min(tx.slots() / ch * ch);
    for &s in &data[..n] {
        let _ = tx.push(s);
    }
}

fn start_output(r: &Routing, shared: &Arc<Shared>) -> Result<(Vec<Stream>, String), String> {
    let src_name = r.source.as_deref().ok_or("Choose a source (virtual cable) device")?;
    let out_name = r.output.as_deref().ok_or("Choose your headset as the output")?;
    if src_name == out_name {
        return Err("Source and output must differ, or the audio would feed back into itself".into());
    }
    if r.mic_output.as_deref() == Some(src_name) {
        return Err("The playback cable and the microphone cable must be two different devices".into());
    }
    let (src, out) = (find(src_name, false)?, find(out_name, false)?);
    let (ic, oc) = (config(&src, false)?, config(&out, false)?);
    let (in_ch, out_ch) = (ic.channels as usize, oc.channels as usize);
    if ![1, 2, 6, 8].contains(&in_ch) {
        return Err(format!("Unsupported source layout: {in_ch} channels"));
    }
    let (mut tx, rx) = RingBuffer::<f32>::new(ic.sample_rate.0 as usize / 2 * in_ch);
    // Loopback capture: an input stream on a render device.
    let capture = src
        .build_input_stream(
            &ic,
            move |d: &[f32], _: &_| push_frames(&mut tx, d, in_ch),
            on_error(shared),
            None,
        )
        .map_err(|e| format!("Capture: {e}"))?;

    let mut feed = Feed::new(rx, ic.sample_rate.0, oc.sample_rate.0, in_ch);
    let rate = oc.sample_rate.0;
    shared.out_rate.store(rate, Relaxed);
    let mut version = shared.params_version.load(Relaxed);
    let mut chain = dsp::Chain::new(rate as f32, shared.params.lock().unwrap().clone());
    let mut scope = Vec::<f32>::with_capacity(spectrum::SIZE * 2);
    let sh = shared.clone();
    let render = out
        .build_output_stream(
            &oc,
            move |d: &mut [f32], _: &_| {
                let v = sh.params_version.load(Relaxed);
                if v != version {
                    if let Ok(p) = sh.params.try_lock() {
                        chain.set_params(p.clone());
                        version = v;
                    }
                }
                let err = feed.prepare(d.len() / out_ch);
                let was_primed = feed.primed;
                let mut frame = [0.0f32; 8];
                let mut peak = 0.0f32;
                for o in d.chunks_mut(out_ch) {
                    o.fill(0.0);
                    if !feed.frame(&mut frame[..in_ch], err) {
                        continue;
                    }
                    let (l, r) = chain.process(&frame[..in_ch], 1.0);
                    if out_ch >= 2 {
                        o[0] = l;
                        o[1] = r;
                    } else {
                        o[0] = 0.5 * (l + r);
                    }
                    peak = peak.max(l.abs()).max(r.abs());
                    if scope.len() < scope.capacity() {
                        scope.push(0.5 * (l + r));
                    }
                }
                // An idle loopback delivers nothing; only count gaps while audio was flowing.
                if was_primed && !feed.primed && peak > 0.01 {
                    sh.underruns.fetch_add(1, Relaxed);
                    feed.widen(ic.sample_rate.0);
                }
                sh.out_peak.fetch_max(peak.to_bits(), Relaxed);
                sh.buffered_us.store(
                    (feed.rx.slots() as u64 / in_ch as u64 * 1_000_000 / ic.sample_rate.0 as u64) as u32,
                    Relaxed,
                );
                if scope.len() > spectrum::SIZE {
                    let cut = scope.len() - spectrum::SIZE;
                    scope.drain(..cut);
                }
                if let Ok(mut s) = sh.scope.try_lock() {
                    s.clear();
                    if peak > 0.0 {
                        s.extend_from_slice(&scope);
                    }
                }
            },
            on_error(shared),
            None,
        )
        .map_err(|e| format!("Playback: {e}"))?;
    capture.play().map_err(|e| e.to_string())?;
    render.play().map_err(|e| e.to_string())?;
    let detail = format!(
        "Playback: {src_name} ({} Hz, {in_ch} ch) to {out_name} ({rate} Hz, {out_ch} ch)",
        ic.sample_rate.0
    );
    log::info!("{detail}");
    Ok((vec![capture, render], detail))
}

fn mono_sink(name: &str, rx: Consumer<f32>, shared: &Arc<Shared>, monitor: bool) -> Result<Stream, String> {
    let d = find(name, false)?;
    let c = config(&d, false)?;
    let ch = c.channels as usize;
    let mut feed = Feed::new(rx, mic::RATE as u32, c.sample_rate.0, 1);
    let sh = shared.clone();
    let mut level = 0.0f32;
    let s = d
        .build_output_stream(
            &c,
            move |out: &mut [f32], _: &_| {
                if monitor {
                    if let Ok(p) = sh.mic.try_lock() {
                        level = if p.monitor { p.monitor_level } else { 0.0 };
                    }
                } else {
                    level = 1.0;
                }
                let err = feed.prepare(out.len() / ch);
                for o in out.chunks_mut(ch) {
                    let mut f = [0.0f32];
                    feed.frame(&mut f, err);
                    o.fill(0.0);
                    for x in o.iter_mut().take(2) {
                        *x = f[0] * level;
                    }
                }
            },
            on_error(shared),
            None,
        )
        .map_err(|e| format!("{name}: {e}"))?;
    s.play().map_err(|e| e.to_string())?;
    Ok(s)
}

fn start_mic(r: &Routing, shared: &Arc<Shared>) -> Result<(Vec<Stream>, String), String> {
    let name = r.mic.as_deref().ok_or("Choose a microphone")?;
    if r.mic_output.is_some() && (r.mic_output == r.output || r.mic_output == r.source) {
        return Err("Send the processed voice to its own virtual cable, not the headset or the playback cable".into());
    }
    let d = find(name, true)?;
    let c = config(&d, true)?;
    let ch = c.channels as usize;
    let rate = c.sample_rate.0;
    let mut sinks = Vec::new();
    let mut producers = Vec::new();
    let mut targets = Vec::new();
    if let Some(n) = &r.mic_output {
        targets.push((n.clone(), false));
    }
    if let Some(n) = &r.output {
        targets.push((n.clone(), true));
    }
    for (n, monitor) in targets {
        let (tx, rx) = RingBuffer::<f32>::new(mic::RATE as usize / 2);
        sinks.push(mono_sink(&n, rx, shared, monitor)?);
        producers.push(tx);
    }
    let mut version = shared.mic_version.load(Relaxed);
    let mut chain = MicChain::new(shared.mic.lock().unwrap().clone());
    let mut rs = DriftResampler::new(rate, mic::RATE as u32);
    let sh = shared.clone();
    let capture = d
        .build_input_stream(
            &c,
            move |data: &[f32], _: &_| {
                let v = sh.mic_version.load(Relaxed);
                if v != version {
                    if let Ok(p) = sh.mic.try_lock() {
                        chain.set_params(p.clone());
                        version = v;
                    }
                }
                let mut frames = data.chunks_exact(ch);
                let mut out = [0.0f32];
                let muted = sh.mic_muted.load(Relaxed);
                let mut peak = 0.0f32;
                while rs.frame(&mut out, 0.0, |f| match frames.next() {
                    Some(x) => {
                        f[0] = x.iter().sum::<f32>() / ch as f32;
                        true
                    }
                    None => false,
                }) {
                    let y = chain.process(out[0]);
                    let y = if muted { 0.0 } else { y };
                    peak = peak.max(y.abs());
                    for p in &mut producers {
                        let _ = p.push(y);
                    }
                }
                sh.mic_peak.fetch_max(peak.to_bits(), Relaxed);
            },
            on_error(shared),
            None,
        )
        .map_err(|e| format!("Microphone: {e}"))?;
    capture.play().map_err(|e| e.to_string())?;
    let mut streams = vec![capture];
    streams.extend(sinks);
    let detail = format!("Microphone: {name} ({rate} Hz, {ch} ch)");
    log::info!("{detail}");
    Ok((streams, detail))
}

/// Short beep on the left (0) or right (1) channel.
fn tone_stream(d: &Device, channel: u8) -> Result<Stream, String> {
    let c = config(d, false)?;
    let (ch, rate) = (c.channels as usize, c.sample_rate.0 as f32);
    let mut t = 0u32;
    let s = d
        .build_output_stream(
            &c,
            move |out: &mut [f32], _: &_| {
                for o in out.chunks_mut(ch) {
                    let time = t as f32 / rate;
                    let env = (time * 40.0).min((0.6 - time) * 40.0).clamp(0.0, 1.0);
                    o.fill(0.0);
                    o[(channel as usize).min(ch - 1)] = (time * 660.0 * std::f32::consts::TAU).sin() * 0.2 * env;
                    t = t.saturating_add(1);
                }
            },
            |e| log::warn!("tone: {e}"),
            None,
        )
        .map_err(|e| e.to_string())?;
    s.play().map_err(|e| e.to_string())?;
    Ok(s)
}
