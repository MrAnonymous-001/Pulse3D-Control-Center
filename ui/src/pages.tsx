import { useEffect, useState } from "react";
import { api, ButtonAction, MixerApp, Params, Snapshot } from "./api";
import { Centerpiece, Level, Panel, Select, Slider, Spectrum, Toggle, dB, pct, useDraft, useMeters } from "./ui";

export type PageProps = { s: Snapshot; run: (p: Promise<unknown>) => void };

const ago = (at: number) => {
  const m = Math.floor((Date.now() / 1000 - at) / 60);
  return m < 1 ? "just now" : m < 60 ? `${m} min ago` : m < 1440 ? `${Math.floor(m / 60)} h ago` : `${Math.floor(m / 1440)} d ago`;
};

/** Never shows a number the adapter didn't send. */
export function headsetSummary(d: Snapshot["device"]) {
  if (!d.dongle) return { title: "USB adapter not found", sub: "Plug in the PULSE 3D wireless adapter", battery: "—", batteryNote: "No device" };
  const seen = d.live ?? d.last;
  if (!seen) return { title: "Adapter connected", sub: "Press a volume button on the headset to get its first status report", battery: "—", batteryNote: "Not reported yet" };
  const st = seen.status;
  const battery = st.charging ? "⚡" : st.battery === null ? "—" : `${st.battery}%`;
  const batteryNote = st.charging ? "Charging (level not reported)" : d.live && d.batterySettling ? "May read high after charging; power-cycle to refresh" : d.live ? "Reported in steps of 10%" : `Last seen ${ago(seen.at)}`;
  if (!d.live) return { title: "Adapter connected", sub: "Waiting for a new report; press a volume button", battery, batteryNote };
  return { title: st.headsetOn ? "Headset connected" : "Headset is off", sub: `Updated ${ago(seen.at)}`, battery: st.headsetOn ? battery : "—", batteryNote: st.headsetOn ? batteryNote : "Headset off" };
}

function patch({ s, run }: PageProps, p: Partial<Params>) {
  s.settings.params = { ...s.settings.params, ...p };
  run(api.act({ type: "params", params: s.settings.params }));
}

function PresetChips({ s, run }: PageProps) {
  return <div className="chips">{s.settings.presets.map(p => (
    <button key={p.name} className={p.name === s.settings.preset ? "chip on" : "chip"} onClick={() => run(api.act({ type: "preset", name: p.name }))}>{p.name}</button>
  ))}</div>;
}

export function Home(props: PageProps) {
  const { s, run } = props;
  const h = headsetSummary(s.device);
  const live = s.device.live?.status;
  const r = s.settings.routing;
  return (
    <div className="grid home">
      <Panel className="hero">
        <Centerpiece active={s.engine.outputRunning} />
        <h1>{h.title}</h1>
        <p className="hint">{h.sub}</p>
        <Spectrum height={110} />
      </Panel>
      <div className="stack">
        <Panel>
          <div className="stats">
            <div><small>Battery</small><strong>{h.battery}</strong><span>{h.batteryNote}</span></div>
            <div><small>Headset volume</small><strong>{live?.headsetOn ? `${live.volume}%` : "—"}</strong><span>Set on the headset</span></div>
            <div><small>Headset mic</small><strong>{live?.headsetOn ? (live.micMuted ? "Muted" : "Live") : "—"}</strong><span>Mute button state</span></div>
          </div>
        </Panel>
        <Panel title="Audio processing" hint={s.engine.outputRunning ? "Running" : r.engineOn ? "Waiting" : "Off"}>
          <Toggle label="Enhance audio" note="Routes your virtual cable through the effects into the headset" checked={r.engineOn} onChange={engineOn => run(api.act({ type: "routing", routing: { ...r, engineOn } }))} />
          <Toggle label="Bypass effects" note="Compare with the original sound (Ctrl+Alt+E)" checked={s.settings.params.bypass} onChange={bypass => patch(props, { bypass })} />
          {s.engine.outputError && <p className="warn">{s.engine.outputError}</p>}
        </Panel>
        <Panel title="Preset"><PresetChips {...props} /></Panel>
      </div>
    </div>
  );
}

const BANDS = ["31", "62", "125", "250", "500", "1k", "2k", "4k", "8k", "16k"];

function Band({ label, gain, onChange }: { label: string; gain: number; onChange: (v: number) => void }) {
  const [v, set] = useDraft(gain);
  return (
    <label>
      <output>{v > 0 ? "+" : ""}{v.toFixed(1)}</output>
      <input type="range" aria-label={`${label} Hz`} min={-12} max={12} step={0.5} value={v} style={{ ["--p" as string]: `${((v + 12) / 24) * 100}%` }} onChange={e => { set(+e.target.value); onChange(+e.target.value); }} />
      <span>{label}</span>
    </label>
  );
}

export function Equalizer(props: PageProps) {
  const { s } = props;
  const p = s.settings.params;
  return (
    <div className="stack">
      <Panel title="10-band equalizer" hint={<button className="link" onClick={() => patch(props, { eq: Array(10).fill(0) })}>Reset bands</button>}>
        <PresetChips {...props} />
        <div className="eq">
          {p.eq.map((g, i) => <Band key={i} label={BANDS[i]} gain={g} onChange={v => patch(props, { eq: p.eq.map((x, j) => (j === i ? v : x)) })} />)}
        </div>
        <Spectrum height={70} />
      </Panel>
      <div className="grid two">
        <Panel title="Tone">
          <Slider label="Bass boost" min={0} max={12} step={0.5} value={p.bass} format={dB} onChange={bass => patch(props, { bass })} />
          <Slider label="Treble" min={-12} max={12} step={0.5} value={p.treble} format={dB} onChange={treble => patch(props, { treble })} />
          <Slider label="Clarity" min={0} max={1} step={0.05} value={p.clarity} format={pct} onChange={clarity => patch(props, { clarity })} />
          <Slider label="Preamp" min={-12} max={12} step={0.5} value={p.preamp} format={dB} onChange={preamp => patch(props, { preamp })} />
        </Panel>
        <Panel title="Space and safety">
          <Toggle label="Virtual surround" note="Turn off Windows Spatial Sound while using this" checked={p.surround} onChange={surround => patch(props, { surround })} />
          <Slider label="Surround strength" min={0} max={1} step={0.05} value={p.surroundAmount} format={pct} onChange={surroundAmount => patch(props, { surroundAmount })} />
          <p className="hint">Real front/back placement needs the cable set to 7.1 and a game that outputs surround. Stereo sources only get a speaker-like widening.</p>
          <Toggle label="Peak limiter" note="Stops boosts from clipping" checked={p.limiter} onChange={limiter => patch(props, { limiter })} />
        </Panel>
      </div>
    </div>
  );
}

export function Mixer({ s, run }: PageProps) {
  const [apps, setApps] = useState<MixerApp[] | null>(null);
  const [error, setError] = useState("");
  useEffect(() => {
    let alive = true;
    const load = () => api.mixerApps().then(a => alive && (setApps(a), setError(""))).catch(e => alive && setError(String(e)));
    load();
    const t = setInterval(() => !document.hidden && load(), 1000);
    return () => { alive = false; clearInterval(t); };
  }, []);
  const st = s.settings;
  const prefs = (p: object) => run(api.act({ type: "prefs", mixerOn: st.mixerOn, balance: st.balance, autoSwitch: st.autoSwitch, accent: st.accent, closeToTray: st.closeToTray, shortcuts: st.shortcuts, ...p }));
  const game = st.balance <= 40 ? 100 : Math.round(((80 - st.balance) / 40) * 100);
  const chat = st.balance >= 40 ? 100 : Math.round((st.balance / 40) * 100);
  return (
    <div className="stack">
      <Panel title="Game / chat balance">
        <Toggle label="Software mixer" note="Controls each app's Windows volume; your original levels come back when off" checked={st.mixerOn} onChange={mixerOn => prefs({ mixerOn })} />
        <div className={st.mixerOn ? "" : "dim"}>
          <div className="balance-labels"><b>Game {game}%</b><b>Chat {chat}%</b></div>
          <Slider label="Balance" min={0} max={80} step={5} value={st.balance} format={v => (v === 40 ? "Centre" : v < 40 ? "Favour game" : "Favour chat")} onChange={balance => prefs({ balance })} />
        </div>
        <p className="hint">Choose what the headset buttons do on the Buttons page. Ctrl+Alt+PageUp / PageDown also move this balance.</p>
      </Panel>
      <Panel title="Applications" hint="Apps appear once they've opened audio">
        {error && <p className="warn">{error}</p>}
        {apps?.length === 0 && <p className="hint">No application is using audio right now.</p>}
        {apps?.map(a => (
          <div className="app-row" key={a.exe}>
            <b>{a.exe.replace(/\.exe$/, "")}</b>
            <div className="chips">{(["game", "chat", "other"] as const).map(role => (
              <button key={role} className={a.role === role ? "chip on" : "chip"} onClick={() => { setApps(apps.map(x => (x.exe === a.exe ? { ...x, role } : x))); run(api.act({ type: "role", exe: a.exe, role })); }}>{role}</button>
            ))}</div>
            <Slider label="Level" min={0} max={1} step={0.01} value={a.level} format={pct} onChange={level => { setApps(apps.map(x => (x.exe === a.exe ? { ...x, level } : x))); run(api.act({ type: "level", exe: a.exe, level })); }} />
          </div>
        ))}
        {!st.mixerOn && <p className="hint">Roles and levels are saved now and applied when the mixer is on.</p>}
      </Panel>
    </div>
  );
}

const ACTIONS: [string, string][] = [
  ["balance", "Move game / chat balance"], ["nothing", "Do nothing"], ["nextPreset", "Next preset"], ["prevPreset", "Previous preset"], ["preset", "Switch to a preset"],
  ["bypass", "Bypass effects on / off"], ["micMute", "Mute processed mic on / off"], ["playPause", "Play / pause media"], ["nextTrack", "Next track"], ["prevTrack", "Previous track"], ["keys", "Press a keyboard shortcut"],
];

function ButtonCard({ title, lit, value, presets, onChange }: { title: string; lit: boolean; value: ButtonAction; presets: string[]; onChange: (a: ButtonAction) => void }) {
  const [kind, setKind] = useState(value.kind);
  const [keys, setKeys] = useState(value.keys ?? "");
  useEffect(() => { setKind(value.kind); if (value.keys) setKeys(value.keys); }, [value.kind, value.keys]);
  const choose = (k: string) => {
    setKind(k);
    if (k === "preset") onChange({ kind: k, name: presets[0] });
    else if (k !== "keys") onChange({ kind: k });
  };
  return (
    <Panel title={title} hint={lit ? "Pressed just now" : undefined} className={lit ? "lit" : ""}>
      <label className="select"><b>{title} does</b>
        <select value={kind} onChange={e => choose(e.target.value)}>{ACTIONS.map(([k, label]) => <option key={k} value={k}>{label}</option>)}</select>
      </label>
      {kind === "preset" && (
        <label className="select"><b>Preset</b>
          <select value={value.name ?? ""} onChange={e => onChange({ kind: "preset", name: e.target.value })}>{presets.map(p => <option key={p}>{p}</option>)}</select>
        </label>
      )}
      {kind === "keys" && (
        <form className="row" onSubmit={e => { e.preventDefault(); onChange({ kind: "keys", keys }); }}>
          <input type="text" aria-label={`${title} shortcut`} value={keys} maxLength={40} placeholder="Ctrl+Shift+M" onChange={e => setKeys(e.target.value)} />
          <button className="btn" disabled={!keys.trim()}>Save</button>
          <span className="hint">{value.kind === "keys" && value.keys === keys ? "Saved" : "Not saved yet"}</span>
        </form>
      )}
    </Panel>
  );
}

export function Buttons({ s, run }: PageProps) {
  const st = s.settings;
  const [lit, setLit] = useState<string | null>(null);
  const count = s.lastPress?.count;
  useEffect(() => {
    if (!s.lastPress || Date.now() / 1000 - s.lastPress.at > 3) return;
    setLit(s.lastPress.button);
    const t = setTimeout(() => setLit(null), 1500);
    return () => clearTimeout(t);
  }, [count]);
  const save = (p: { chat?: ButtonAction; game?: ButtonAction; swap?: boolean }) =>
    run(api.act({ type: "buttons", chat: st.buttonChat, game: st.buttonGame, swap: st.swapButtons, ...p }));
  const names = st.presets.map(p => p.name);
  const needsMixer = !st.mixerOn && [st.buttonChat, st.buttonGame].some(a => a.kind === "balance");
  return (
    <div className="stack">
      {needsMixer && (
        <Panel>
          <p className="warn">Balance changes are only heard when the software mixer is on.</p>
          <div className="row"><button className="btn" onClick={() => run(api.act({ type: "prefs", mixerOn: true, balance: st.balance, autoSwitch: st.autoSwitch, accent: st.accent, closeToTray: st.closeToTray, shortcuts: st.shortcuts }))}>Turn mixer on</button></div>
        </Panel>
      )}
      <div className="grid two">
        <ButtonCard title="CHAT button" lit={lit === "chat"} value={st.buttonChat} presets={names} onChange={chat => save({ chat })} />
        <ButtonCard title="GAME button" lit={lit === "game"} value={st.buttonGame} presets={names} onChange={game => save({ game })} />
      </div>
      <Panel title="Check detection" hint={s.lastPress ? `Last press: ${s.lastPress.button.toUpperCase()}` : "No press seen yet"}>
        <p className="hint">Press CHAT on the headset. Its card should light up. If GAME lights up instead, turn this on.</p>
        <Toggle label="Swap CHAT and GAME" checked={st.swapButtons} onChange={swap => save({ swap })} />
        <p className="hint">To choose which apps count as game or chat, use the Mixer page. Some games, and apps run as administrator, ignore shortcuts sent this way.</p>
      </Panel>
    </div>
  );
}

function NameAdd({ placeholder, onAdd }: { placeholder: string; onAdd: (n: string) => void }) {
  const [n, set] = useState("");
  return (
    <form className="row" onSubmit={e => { e.preventDefault(); if (n.trim()) { onAdd(n); set(""); } }}>
      <input type="text" value={n} maxLength={40} placeholder={placeholder} onChange={e => set(e.target.value)} />
      <button className="btn" disabled={!n.trim()}>Save</button>
    </form>
  );
}

export function Microphone({ s, run }: PageProps & { devices?: unknown }) {
  const m = s.settings.mic;
  const r = s.settings.routing;
  const set = (p: Partial<typeof m>) => {
    s.settings.mic = { ...s.settings.mic, ...p };
    run(api.act({ type: "mic", params: s.settings.mic }));
  };
  return (
    <div className="grid two">
      <Panel title="Input" hint={s.engine.micRunning ? "Running" : r.micOn ? "Waiting" : "Off"}>
        <Toggle label="Process microphone" checked={r.micOn} onChange={micOn => run(api.act({ type: "routing", routing: { ...r, micOn } }))} />
        <Level pick={x => x.micPeak} />
        {s.engine.micError && <p className="warn">{s.engine.micError}</p>}
        <Toggle label="Mute processed mic" note="Ctrl+Alt+M" checked={s.micMuted} onChange={muted => run(api.act({ type: "micMute", muted }))} />
        <Toggle label="Hear yourself" note="Software monitoring has a short delay; the headset's own monitor button does not" checked={m.monitor} onChange={monitor => set({ monitor })} />
        <Slider label="Monitor level" min={0} max={1} step={0.05} value={m.monitorLevel} format={pct} onChange={monitorLevel => set({ monitorLevel })} />
        {!r.micOutput && <p className="hint">To let Discord or games hear the processed voice, pick a second virtual cable on the Setup page.</p>}
      </Panel>
      <div className="stack">
        <Panel title="Processing">
          <Slider label="Gain" min={-12} max={24} step={0.5} value={m.gain} format={dB} onChange={gain => set({ gain })} />
          <Toggle label="Noise suppression" note="RNNoise, adds about 10 ms" checked={m.suppression} onChange={suppression => set({ suppression })} />
          <Toggle label="Noise gate" checked={m.gate} onChange={gate => set({ gate })} />
          <Slider label="Gate opens above" min={-80} max={-10} value={m.gateThreshold} format={v => `${v} dBFS`} onChange={gateThreshold => set({ gateThreshold })} />
          <Slider label="Voice enhancement" min={0} max={1} step={0.05} value={m.voice} format={pct} onChange={voice => set({ voice })} />
        </Panel>
        <Panel title="Mic profiles">
          <div className="chips">{s.settings.micProfiles.map(p => <button key={p.name} className="chip" onClick={() => run(api.act({ type: "micProfile", name: p.name }))}>{p.name}</button>)}</div>
          <NameAdd placeholder="Save current settings as…" onAdd={name => run(api.act({ type: "saveMicProfile", name }))} />
        </Panel>
      </div>
    </div>
  );
}

export function Profiles(props: PageProps) {
  const { s, run } = props;
  const st = s.settings;
  const [msg, setMsg] = useState("");
  const [drafts, setDrafts] = useState<Record<string, string>>({});
  return (
    <div className="stack">
      <Panel title="Save what you're hearing">
        <NameAdd placeholder="New preset name" onAdd={name => run(api.act({ type: "savePreset", name }))} />
        <div className="row">
          <button className="btn ghost" onClick={() => run(api.call("export_presets"))}>Export…</button>
          <button className="btn ghost" onClick={() => run(api.call<number | null>("import_presets").then(n => n !== null && setMsg(`Imported ${n} preset(s)`)))}>Import…</button>
          <span className="hint">{msg}</span>
        </div>
      </Panel>
      <Panel title="Per-game profiles">
        <Toggle label="Switch automatically" note="Applies a preset when its program is in the foreground" checked={st.autoSwitch} onChange={autoSwitch => run(api.act({ type: "prefs", mixerOn: st.mixerOn, balance: st.balance, autoSwitch, accent: st.accent, closeToTray: st.closeToTray, shortcuts: st.shortcuts }))} />
        {st.presets.map(p => (
          <div className="preset-row" key={p.name}>
            <button className={p.name === st.preset ? "chip on" : "chip"} onClick={() => run(api.act({ type: "preset", name: p.name }))}>{p.name}</button>
            <input type="text" aria-label={`Programs for ${p.name}`} placeholder="Programs, e.g. eldenring.exe, cs2.exe" value={drafts[p.name] ?? p.apps.join(", ")}
              onChange={e => setDrafts({ ...drafts, [p.name]: e.target.value })}
              onBlur={() => { const d = drafts[p.name]; if (d !== undefined) { run(api.act({ type: "presetApps", name: p.name, apps: d.split(",") })); const { [p.name]: _, ...rest } = drafts; setDrafts(rest); } }}
              onKeyDown={e => e.key === "Enter" && e.currentTarget.blur()} />
            {p.builtin ? <span /> : <button className="link" onClick={() => run(api.act({ type: "deletePreset", name: p.name }))}>Delete</button>}
          </div>
        ))}
      </Panel>
    </div>
  );
}

export function Setup({ s, run }: PageProps) {
  const [d, setD] = useState<{ outputs: string[]; inputs: string[] }>({ outputs: [], inputs: [] });
  const scan = () => run(api.devices().then(setD));
  useEffect(scan, []);
  const r = s.settings.routing;
  const set = (p: object) => {
    s.settings.routing = { ...s.settings.routing, ...p };
    run(api.act({ type: "routing", routing: s.settings.routing }));
  };
  return (
    <div className="stack">
      <Panel title="How audio gets processed">
        <p className="hint">Windows only lets an app change other programs' sound if it passes through a virtual device. Install the free VB-CABLE, set <b>CABLE Input</b> as your default output, then choose it as the source below. Your headset stays the output.</p>
        <div className="row">
          <button className="btn ghost" onClick={() => run(api.call("open_link", { which: "cable" }))}>Get VB-CABLE</button>
          <button className="btn ghost" onClick={() => run(api.call("open_link", { which: "sound" }))}>Windows sound settings</button>
          <button className="btn ghost" onClick={scan}>Rescan devices</button>
        </div>
      </Panel>
      <div className="grid two">
        <Panel title="Playback">
          <Select label="Source (virtual cable)" value={r.source} options={d.outputs} onChange={source => set({ source })} />
          <Select label="Headset output" value={r.output} options={d.outputs} onChange={output => set({ output })} />
          <div className="row">
            <button className="btn ghost" onClick={() => run(api.call("test_tone", { channel: 0 }))}>Test left</button>
            <button className="btn ghost" onClick={() => run(api.call("test_tone", { channel: 1 }))}>Test right</button>
          </div>
        </Panel>
        <Panel title="Microphone">
          <Select label="Headset microphone" value={r.mic} options={d.inputs} onChange={mic => set({ mic })} />
          <Select label="Send processed voice to (second cable)" value={r.micOutput} options={d.outputs} empty="Nowhere (monitor only)" onChange={micOutput => set({ micOutput })} />
          <p className="hint">Then select that cable's output as the microphone in your chat app. A second cable is needed, for example VB-Audio's A+B pack.</p>
        </Panel>
      </div>
    </div>
  );
}

export function Device({ s, run }: PageProps) {
  const d = s.device;
  const [m, setM] = useState({ bufferedMs: 0, underruns: 0 });
  const [report, setReport] = useState("");
  useMeters(x => setM(prev => (Math.abs(prev.bufferedMs - x.bufferedMs) > 2 || prev.underruns !== x.underruns ? x : prev)));
  return (
    <div className="stack">
      <Panel title="USB adapter" hint="Read-only: nothing is ever written to it">
        <dl>
          <dt>Adapter</dt><dd>{d.dongle ? "Detected (054C:0D5E)" : "Not detected"}</dd>
          <dt>Status channel</dt><dd>{d.listening ? "Listening" : "Not open"}</dd>
          <dt>Adapter firmware</dt><dd>{d.interfaces[0] ? `${d.interfaces[0].release >> 8}.${(d.interfaces[0].release & 255).toString(16).padStart(2, "0")}` : "—"}</dd>
          <dt>HID collections</dt><dd>{d.interfaces.length ? d.interfaces.map((i, n) => <code key={n}>{`MI_0${i.interfaceNumber} ${i.usagePage.toString(16).padStart(4, "0")}:${i.usage.toString(16).padStart(4, "0")}`}</code>) : "—"}</dd>
        </dl>
        {d.error && <p className="warn">{d.error}</p>}
      </Panel>
      <Panel title="What the adapter allows">
        <ul className="caps">
          <li className="yes">Battery, charging, power, mic mute, volume and CHAT/GAME position are reported when they change</li>
          <li className="no">The PC can't request status, so values appear after the first change</li>
          <li className="no">Headset volume, sidetone, on-board EQ and hardware balance can't be set: the adapter rejected every write in published tests</li>
          <li className="no">The monitor button sends nothing to the PC</li>
        </ul>
      </Panel>
      <Panel title="Audio diagnostics">
        {s.engine.detail.map(x => <p key={x}>{x}</p>)}
        <p className="hint">App buffer {m.bufferedMs.toFixed(0)} ms (Windows and the wireless link add more) · dropouts {m.underruns}</p>
        <div className="row">
          <button className="btn ghost" onClick={() => run(api.call<string>("diagnostics").then(setReport))}>Show report</button>
          <button className="btn ghost" onClick={() => run(api.call("export_diagnostics"))}>Export…</button>
        </div>
        {report && <pre>{report}</pre>}
      </Panel>
    </div>
  );
}

const ACCENTS = ["#7c6cff", "#2fb8ff", "#21d4a3", "#ff5c8a", "#ff8a3d"];

export function SettingsPage({ s, run }: PageProps) {
  const st = s.settings;
  const prefs = (p: object) => run(api.act({ type: "prefs", mixerOn: st.mixerOn, balance: st.balance, autoSwitch: st.autoSwitch, accent: st.accent, closeToTray: st.closeToTray, shortcuts: st.shortcuts, ...p }));
  return (
    <div className="grid two">
      <Panel title="Appearance">
        <div className="swatches">
          {ACCENTS.map(c => <button key={c} aria-label={`Accent ${c}`} className={st.accent === c ? "on" : ""} style={{ background: c }} onClick={() => prefs({ accent: c })} />)}
          <input type="color" aria-label="Custom accent" value={st.accent} onChange={e => prefs({ accent: e.target.value })} />
        </div>
      </Panel>
      <Panel title="Behaviour">
        <Toggle label="Start with Windows" checked={s.autostart} onChange={enabled => run(api.call("set_autostart", { enabled }))} />
        <Toggle label="Close to system tray" checked={st.closeToTray} onChange={closeToTray => prefs({ closeToTray })} />
        <Toggle label="Global shortcuts" checked={st.shortcuts} onChange={shortcuts => prefs({ shortcuts })} />
      </Panel>
      <Panel title="Shortcuts">
        <dl>
          <dt>Ctrl+Alt+E</dt><dd>Bypass effects</dd><dt>Ctrl+Alt+P</dt><dd>Next preset</dd><dt>Ctrl+Alt+M</dt><dd>Mute processed mic</dd>
          <dt>Ctrl+Alt+PageDown</dt><dd>Balance toward game</dd><dt>Ctrl+Alt+PageUp</dt><dd>Balance toward chat</dd>
        </dl>
      </Panel>
      <Panel title="About">
        <p>Version {s.version}</p>
        <p className="hint">Independent project, not made or endorsed by Sony. This build has no automatic updater; install newer builds over it and your settings are kept.</p>
      </Panel>
    </div>
  );
}
