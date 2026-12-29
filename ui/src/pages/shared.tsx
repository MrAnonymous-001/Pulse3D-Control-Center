import { useState } from "react";
import { api, Params, Snapshot } from "../lib/api";

export type PageProps = { s: Snapshot; run: (p: Promise<unknown>) => void };

export const ago = (at: number) => {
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

export function patch({ s, run }: PageProps, p: Partial<Params>) {
  s.settings.params = { ...s.settings.params, ...p };
  run(api.act({ type: "params", params: s.settings.params }));
}

export function PresetChips({ s, run }: PageProps) {
  return <div className="chips">{s.settings.presets.map(p => (
    <button key={p.name} className={p.name === s.settings.preset ? "chip on" : "chip"} onClick={() => run(api.act({ type: "preset", name: p.name }))}>{p.name}</button>
  ))}</div>;
}

export function NameAdd({ placeholder, onAdd }: { placeholder: string; onAdd: (n: string) => void }) {
  const [n, set] = useState("");
  return (
    <form className="row" onSubmit={e => { e.preventDefault(); if (n.trim()) { onAdd(n); set(""); } }}>
      <input type="text" value={n} maxLength={40} placeholder={placeholder} onChange={e => set(e.target.value)} />
      <button className="btn" disabled={!n.trim()}>Save</button>
    </form>
  );
}

