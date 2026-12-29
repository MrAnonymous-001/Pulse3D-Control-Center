import { useEffect, useState } from "react";
import { api, MixerApp } from "../lib/api";
import { Level, Panel, Slider, Toggle, pct } from "../components/ui";
import { PageProps } from "./shared";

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
        <div>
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
        {!st.mixerOn && <p className="hint">Move any slider to switch the mixer on. Apps count as game unless they are known chat apps.</p>}
      </Panel>
    </div>
  );
}
