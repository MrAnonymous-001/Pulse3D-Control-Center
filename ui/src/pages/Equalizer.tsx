import { useEffect, useState } from "react";
import { api } from "../lib/api";
import { Panel, Slider, Spectrum, Toggle, dB, pct, useDraft } from "../components/ui";
import { PageProps, patch, PresetChips } from "./shared";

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
  const r = s.settings.routing;
  const [apo, setApo] = useState(false);
  useEffect(() => { api.call<boolean>("apo_active").then(setApo); }, []);
  return (
    <div className="stack">
      {apo ? (
        <Panel><p className="hint">Equalizer APO detected. These sliders apply straight to Windows audio. Tick your headset in its Configurator and restart once.</p></Panel>
      ) : !s.engine.outputRunning && (
        <Panel>
          <p className="warn">The equaliser is off, so these sliders don't change your sound yet. Easiest fix: install the free Equalizer APO, tick your headset, restart, then reopen this app.{s.engine.outputError ? ` (${s.engine.outputError})` : ""}</p>
          <div className="row">
            <button className="btn" onClick={() => props.run(api.act({ type: "routing", routing: { ...r, engineOn: true } }))}>Turn equaliser on</button>
            <button className="btn ghost" onClick={() => props.run(api.call("open_link", { which: "apo" }))}>Get Equalizer APO</button>
          </div>
        </Panel>
      )}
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
