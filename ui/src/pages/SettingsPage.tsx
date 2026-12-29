import { api } from "../lib/api";
import { Panel, Slider, Toggle } from "../components/ui";
import { PageProps } from "./shared";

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
      <Panel title="Battery reminder">
        <Slider label="Remind me at" value={st.batteryAlert} min={0} max={90} step={10} format={v => v ? `${v}%` : "Off"} onChange={batteryAlert => prefs({ batteryAlert })} />
        <p className="hint">The headset reports battery in 10% steps.</p>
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
