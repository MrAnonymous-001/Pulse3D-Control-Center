import { useState } from "react";
import { api } from "../lib/api";
import { Panel, useMeters } from "../components/ui";
import { PageProps } from "./shared";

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
