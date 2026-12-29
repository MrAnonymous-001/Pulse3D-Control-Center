
import { api } from "../lib/api";
import { Level, Panel, Slider, Toggle, dB, pct } from "../components/ui";
import { PageProps, NameAdd } from "./shared";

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
