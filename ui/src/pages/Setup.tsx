import { useEffect, useState } from "react";
import { api } from "../lib/api";
import { Panel, Select } from "../components/ui";
import { PageProps } from "./shared";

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
        <p className="hint">Windows only lets an app change other programs' sound if it passes through a virtual device. Install the free VB-CABLE, then choose <b>CABLE Input</b> as the source below. The app makes it your default output while the equaliser runs, and switches back afterwards.</p>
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
