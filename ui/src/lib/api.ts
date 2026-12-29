import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";

export type Params = { eq: number[]; preamp: number; bass: number; treble: number; clarity: number; surround: boolean; surroundAmount: number; limiter: boolean; bypass: boolean };
export type Mic = { gain: number; suppression: boolean; gate: boolean; gateThreshold: number; voice: number; monitor: boolean; monitorLevel: number };
export type Routing = { source: string | null; output: string | null; mic: string | null; micOutput: string | null; engineOn: boolean; micOn: boolean };
export type ButtonAction = { kind: string; name?: string; keys?: string; path?: string };
export type Role = "game" | "chat" | "other";
export type Settings = {
  params: Params; preset: string; presets: { name: string; params: Params; builtin: boolean; apps: string[] }[];
  mic: Mic; micProfiles: { name: string; params: Mic }[]; routing: Routing;
  mixerOn: boolean; buttonChat: ButtonAction; buttonGame: ButtonAction; swapButtons: boolean; balance: number; autoSwitch: boolean; accent: string; closeToTray: boolean; shortcuts: boolean; batteryAlert: number;
};
export type Status = { headsetOn: boolean; micMuted: boolean; battery: number | null; charging: boolean; balance: number; volume: number; event: unknown };
export type Seen = { status: Status; at: number };
export type Device = { dongle: boolean; listening: boolean; live: Seen | null; last: Seen | null; batterySettling: boolean; error: string | null;
  interfaces: { usagePage: number; usage: number; interfaceNumber: number; product: string; manufacturer: string; release: number }[] };
export type Snapshot = { settings: Settings; device: Device; engine: { outputRunning: boolean; micRunning: boolean; outputError: string | null; micError: string | null; detail: string[] }; notice: string | null; micMuted: boolean; lastPress: { button: "chat" | "game"; at: number; count: number } | null; autostart: boolean; version: string };
export type Meters = { spectrum: number[]; outPeak: number; micPeak: number; bufferedMs: number; underruns: number };
export type MixerApp = { exe: string; role: Role; level: number; volume: number };

export const api = {
  snapshot: () => invoke<Snapshot>("snapshot"),
  meters: () => invoke<Meters | null>("meters"),
  devices: () => invoke<{ outputs: string[]; inputs: string[] }>("devices"),
  mixerApps: () => invoke<MixerApp[]>("mixer_apps"),
  act: (action: Record<string, unknown>) => invoke<void>("act", { action }),
  call: <T = void>(cmd: string, args?: Record<string, unknown>) => invoke<T>(cmd, args),
  onChanged: (f: () => void) => listen("changed", f),
};
