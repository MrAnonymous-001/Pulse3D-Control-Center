import { useState } from "react";
import { api } from "../lib/api";
import { Panel, Toggle } from "../components/ui";
import { PageProps, NameAdd } from "./shared";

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
