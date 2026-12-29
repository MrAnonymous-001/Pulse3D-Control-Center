import { api } from "../lib/api";
import { Centerpiece, Panel, Spectrum, Toggle } from "../components/ui";
import { PageProps, headsetSummary, patch, PresetChips } from "./shared";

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
