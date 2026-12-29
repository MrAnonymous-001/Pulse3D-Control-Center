import { useEffect, useState } from "react";
import { api, ButtonAction } from "../lib/api";
import { Panel, Toggle } from "../components/ui";
import { PageProps } from "./shared";

const ACTIONS: [string, string][] = [
  ["balance", "Move game / chat balance"], ["nothing", "Do nothing"], ["nextPreset", "Next preset"], ["prevPreset", "Previous preset"], ["preset", "Switch to a preset"],
  ["bypass", "Bypass effects on / off"], ["micMute", "Mute processed mic on / off"], ["playPause", "Play / pause media"], ["nextTrack", "Next track"], ["prevTrack", "Previous track"], ["keys", "Press a keyboard shortcut"],
  ["run", "Open a file or program"], ["volumeMute", "Mute PC volume"], ["screenshot", "Screenshot (snip)"], ["showApp", "Open Control Center"], ["batteryStatus", "Show battery level"],
];

function ButtonCard({ title, lit, value, presets, onChange }: { title: string; lit: boolean; value: ButtonAction; presets: string[]; onChange: (a: ButtonAction) => void }) {
  const [kind, setKind] = useState(value.kind);
  const [keys, setKeys] = useState(value.keys ?? "");
  useEffect(() => { setKind(value.kind); if (value.keys) setKeys(value.keys); }, [value.kind, value.keys]);
  const choose = (k: string) => {
    setKind(k);
    if (k === "preset") onChange({ kind: k, name: presets[0] });
    else if (k !== "keys" && k !== "run") onChange({ kind: k });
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
      {kind === "run" && (
        <div className="row">
          <button className="btn" onClick={() => api.call<string | null>("pick_file").then(path => path && onChange({ kind: "run", path }))}>Choose file…</button>
          <span className="hint">{value.path ?? "No file chosen"}</span>
        </div>
      )}
      <div className="row"><button className="btn" disabled={kind !== value.kind} onClick={() => api.call("test_button", { chat: title.startsWith("CHAT") })}>Test</button></div>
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
