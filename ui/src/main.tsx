import { ReactNode, StrictMode, useCallback, useEffect, useState } from "react";
import { createRoot } from "react-dom/client";
import "@fontsource-variable/manrope";
import "@fontsource-variable/sora";
import { api, Snapshot } from "./lib/api";
import { Buttons, Creator, Device, Equalizer, Home, Microphone, Mixer, PageProps, Profiles, SettingsPage, Setup, headsetSummary } from "./pages";
import "./styles/style.css";

const PAGES: [string, (p: PageProps) => ReactNode, string][] = [
  ["Home", Home, "M3 11l9-8 9 8v9a1 1 0 01-1 1h-5v-6H9v6H4a1 1 0 01-1-1z"],
  ["Equalizer", Equalizer, "M5 3v7M5 14v7M12 3v3M12 10v11M19 3v11M19 18v3M2 14h6M9 6h6M16 18h6"],
  ["Mixer", Mixer, "M3 8h13l-3-3M21 16H8l3 3"],
  ["Buttons", Buttons, "M8 6h8a6 6 0 010 12H8A6 6 0 018 6zM8 10v4M6 12h4M15 11h.01M17 13h.01"],
  ["Microphone", Microphone, "M12 3a3 3 0 013 3v6a3 3 0 01-6 0V6a3 3 0 013-3zM5 11a7 7 0 0014 0M12 18v3"],
  ["Profiles", Profiles, "M4 5h16M4 12h16M4 19h10"],
  ["Setup", Setup, "M9 2v6M15 2v6M6 8h12v3a6 6 0 01-12 0zM12 17v5"],
  ["Device", Device, "M3 12h4l3 8 4-16 3 8h4"],
  ["Settings", SettingsPage, "M12 8a4 4 0 100 8 4 4 0 000-8zM12 2v3M12 19v3M2 12h3M19 12h3M5 5l2 2M17 17l2 2M5 19l2-2M17 7l2-2"],
  ["Creator", Creator, "M3 7l4 4 5-7 5 7 4-4-2 12H5z"],
];

function App() {
  const [s, setS] = useState<Snapshot | null>(null);
  const [page, setPage] = useState(0);
  const [error, setError] = useState("");
  const refresh = useCallback(() => api.snapshot().then(setS).catch(e => setError(String(e))), []);
  useEffect(() => {
    refresh();
    const un = api.onChanged(refresh);
    const t = setInterval(() => !document.hidden && refresh(), 30000); // keeps "x min ago" honest
    return () => { clearInterval(t); un.then(f => f()); };
  }, [refresh]);
  useEffect(() => { if (s) document.documentElement.style.setProperty("--accent", s.settings.accent); }, [s?.settings.accent]);
  const run = useCallback((p: Promise<unknown>) => { p.then(() => setError("")).catch(e => setError(String(e))); }, []);
  if (!s) return <div className="loading">{error || "Starting…"}</div>;
  const [name, Page] = PAGES[page];
  const h = headsetSummary(s.device);
  return (
    <div className="shell">
      <nav>
        <div className="brand"><i />PULSE 3D<small>Control Center</small></div>
        {PAGES.map(([n, , icon], i) => (
          <button key={n} className={i === page ? "on" : ""} aria-current={i === page ? "page" : undefined} onClick={() => setPage(i)} title={n}>
            <svg viewBox="0 0 24 24"><path d={icon} /></svg><span>{n}</span>
          </button>
        ))}
        <div className="device-pill"><em className={s.device.live?.status.headsetOn ? "dot on" : "dot"} /><span>{h.title}<small>{h.battery !== "—" ? `Battery ${h.battery}` : h.batteryNote}</small></span></div>
      </nav>
      <main>
        {(error || s.notice) && <div className="banner" role="alert">{error || s.notice}{error && <button className="link" onClick={() => setError("")}>Dismiss</button>}</div>}
        <div className="page" key={name}>
          {name !== "Home" && <h1>{name}</h1>}
          <Page s={s} run={run} />
        </div>
      </main>
    </div>
  );
}

createRoot(document.getElementById("root")!).render(<StrictMode><App /></StrictMode>);
