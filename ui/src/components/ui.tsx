import { ReactNode, useEffect, useRef, useState } from "react";
import { api, Meters } from "../lib/api";

/** Follows the pointer immediately, then re-syncs with what the backend stored. */
export function useDraft(value: number) {
  const [draft, set] = useState(value);
  useEffect(() => set(value), [value]);
  return [draft, set] as const;
}

export const Panel = ({ title, hint, children, className = "" }: { title?: string; hint?: ReactNode; children: ReactNode; className?: string }) => (
  <section className={"panel " + className}>
    {title && <header><h2>{title}</h2>{hint && <span className="hint">{hint}</span>}</header>}
    {children}
  </section>
);

export const Toggle = ({ label, checked, onChange, note }: { label: string; checked: boolean; onChange: (v: boolean) => void; note?: string }) => (
  <label className="toggle">
    <span><b>{label}</b>{note && <small>{note}</small>}</span>
    <input type="checkbox" role="switch" checked={checked} onChange={e => onChange(e.target.checked)} />
  </label>
);

export function Slider({ label, value, min, max, step = 1, format, onChange }: { label: string; value: number; min: number; max: number; step?: number; format?: (v: number) => string; onChange: (v: number) => void }) {
  const [draft, setDraft] = useDraft(value);
  return (
    <label className="slider">
      <span><b>{label}</b><output>{format ? format(draft) : draft}</output></span>
      <input type="range" aria-label={label} min={min} max={max} step={step} value={draft} style={{ ["--p" as string]: `${((draft - min) / (max - min)) * 100}%` }} onChange={e => { setDraft(+e.target.value); onChange(+e.target.value); }} />
    </label>
  );
}

export const Select = ({ label, value, options, onChange, empty = "Not selected" }: { label: string; value: string | null; options: string[]; onChange: (v: string | null) => void; empty?: string }) => (
  <label className="select">
    <b>{label}</b>
    <select value={value ?? ""} onChange={e => onChange(e.target.value || null)}>
      <option value="">{empty}</option>
      {value && !options.includes(value) && <option value={value}>{value} (not connected)</option>}
      {options.map(o => <option key={o}>{o}</option>)}
    </select>
  </label>
);

export const dB = (v: number) => `${v > 0 ? "+" : ""}${v.toFixed(1)} dB`;
export const pct = (v: number) => `${Math.round(v * 100)}%`;

/** One shared polling loop; it stops while the window is hidden. */
const subscribers = new Set<(m: Meters) => void>();
let timer: number | undefined;
function pump() {
  timer = window.setTimeout(async () => {
    if (!document.hidden) {
      try { const m = await api.meters(); if (m) subscribers.forEach(f => f(m)); } catch { /* backend busy or closing */ }
    }
    if (subscribers.size) pump(); else timer = undefined;
  }, 50);
}
export function useMeters(f: (m: Meters) => void) {
  const ref = useRef(f);
  ref.current = f;
  useEffect(() => {
    const s = (m: Meters) => ref.current(m);
    subscribers.add(s);
    if (timer === undefined) pump();
    return () => { subscribers.delete(s); };
  }, []);
}

export function Spectrum({ height = 120 }: { height?: number }) {
  const canvas = useRef<HTMLCanvasElement>(null);
  const shown = useRef<number[]>([]);
  useMeters(m => {
    const c = canvas.current; if (!c) return;
    const dpr = window.devicePixelRatio || 1;
    const w = c.clientWidth * dpr, h = c.clientHeight * dpr;
    if (c.width !== w || c.height !== h) { c.width = w; c.height = h; }
    const g = c.getContext("2d")!;
    const accent = getComputedStyle(document.documentElement).getPropertyValue("--accent").trim();
    g.clearRect(0, 0, w, h);
    const bw = w / m.spectrum.length;
    const grad = g.createLinearGradient(0, h, 0, 0);
    grad.addColorStop(0, accent + "30"); grad.addColorStop(1, accent);
    g.fillStyle = grad;
    m.spectrum.forEach((v, i) => {
      const s = (shown.current[i] = Math.max(v, (shown.current[i] ?? 0) * 0.82));
      const bh = Math.max(2 * dpr, s * h);
      g.beginPath(); g.roundRect(i * bw + bw * 0.18, h - bh, bw * 0.64, bh, 3 * dpr); g.fill();
    });
  });
  return <canvas ref={canvas} className="spectrum" style={{ height }} aria-label="Output spectrum" />;
}

export function Level({ pick }: { pick: (m: Meters) => number }) {
  const [v, set] = useState(0);
  useMeters(m => set(prev => Math.max(pick(m), prev * 0.85)));
  const db = 20 * Math.log10(Math.max(v, 1e-4));
  return <div className="level" role="meter" aria-valuenow={Math.round(db)}><i style={{ width: `${Math.max(0, (db + 60) / 60) * 100}%` }} /><span>{db <= -60 ? "silent" : `${db.toFixed(0)} dBFS`}</span></div>;
}

/** Original headphone artwork; the rings breathe with the real output level. */
export function Centerpiece({ active }: { active: boolean }) {
  const box = useRef<HTMLDivElement>(null);
  const smooth = useRef(0);
  useMeters(m => {
    smooth.current = Math.max(m.outPeak, smooth.current * 0.86);
    box.current?.style.setProperty("--level", smooth.current.toFixed(3));
  });
  return (
    <div ref={box} className={"centre" + (active ? " on" : "")}>
      <i className="ring r1" /><i className="ring r2" /><i className="ring r3" />
      <svg viewBox="0 0 240 240" aria-hidden="true">
        <defs>
          <linearGradient id="shell" x1="0" y1="0" x2="1" y2="1"><stop offset="0" stopColor="#f4f5ff" /><stop offset="1" stopColor="#8f93b8" /></linearGradient>
        </defs>
        <path d="M45 135C40 66 76 32 120 32s80 34 75 103" fill="none" stroke="url(#shell)" strokeWidth="14" strokeLinecap="round" />
        <path d="M58 128C56 78 84 52 120 52s64 26 62 76" fill="none" stroke="#2a2d45" strokeWidth="9" strokeLinecap="round" />
        {[32, 160].map(x => (
          <g key={x}>
            <rect x={x} y="112" width="48" height="86" rx="23" fill="url(#shell)" />
            <rect x={x + 10} y="126" width="28" height="58" rx="14" fill="#171928" />
            <rect className="glow" x={x + 21} y="138" width="6" height="34" rx="3" />
          </g>
        ))}
      </svg>
    </div>
  );
}
