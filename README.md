# PULSE 3D Control Center 0.2.0

Unofficial Windows companion for the Sony PULSE 3D wireless headset (CFI-ZWH1) with its USB
adapter (054C:0D5E). Not made or endorsed by Sony.

**Status: first build. It has not yet been run on Windows or with a real headset.**

## Install
Run `PULSE3D-Control-Center-Setup.exe`. The installer is unsigned, so SmartScreen will warn
("More info" > "Run anyway"). Needs Windows 10/11 x64 with the Microsoft Edge WebView2 Runtime
(preinstalled on Windows 11).

## Set up audio processing
1. Install VB-CABLE (https://vb-audio.com/Cable/) and reboot.
2. The app makes **CABLE Input** the default output while processing runs, and switches back afterwards.
3. In the app, Setup: Source = CABLE Input, Headset output = your headset.
4. Home: turn on **Enhance audio**.
For 7.1 surround, configure CABLE Input as 7.1 in the classic Sound control panel.
To send the processed microphone to chat apps you need a second cable (VB-Audio A+B).
If you quit the app, set your headset as the default output again or you'll hear nothing.

## Checkout 

<p align="center">
  <img src="docs/media/home.png" alt="Home" width="85%">
</p>

<p align="center">
  <img src="docs/media/settings.png" alt="Settings" width="85%">
</p>

## First-run checklist (please report what happens)
| # | Do this | Expected |
|---|---|---|
| 1 | Plug in the adapter | Home shows "Adapter connected" |
| 2 | Press headset volume | Battery, volume, mic state appear |
| 3 | Press the mic mute button | Headset mic shows Muted / Live |
| 4 | Open Buttons, press CHAT then GAME | The matching card lights up (else use Swap); the chosen action runs |
| 5 | Pull the adapter out, plug it back | Status drops, then returns on the next button press |
| 6 | Turn on Enhance audio, change the EQ | Sound changes without restarting apps |
| 7 | Setup: Test left / Test right | Beep on the correct side |
| 8 | Process microphone + Hear yourself | You hear your voice |
| 9 | Device: Export report | Send this file back if anything above fails |

## Hardware: what is and isn't possible
The adapter pushes an 8-byte status report (ID 0xB0, usage page 0xFF01) when something changes.
This app only reads it. Published tests found it rejects status requests and writes, so headset
volume, sidetone, on-board EQ and hardware chat/game balance cannot be set from the PC. The
software mixer stands in for the last one.

The protocol was worked out by others from passive captures. Thanks to
github.com/medinpiranej/headset-stats, github.com/Matheus-Gomez/pulse3d-control and
github.com/Ashraf-Obay/pulse3d-battery.

## Not included
- Automatic updates (needs a release server and signing key).
- A built-in virtual audio driver (needs a signed Windows kernel driver), hence VB-CABLE.

## Files
Settings, last status and `app.log` live in `%APPDATA%\local.pulse3d.control`.

## Build from source
On Windows with Rust (MSVC) and Node: `cd ui && npm ci && npm run build`, then
`cargo build --release -p pulse3d-control --features tauri/custom-protocol`.
Tests: `cargo test -p p3d-core`.

## Equaliser without VB-CABLE
Install Equalizer APO, tick the headset in its Configurator and restart. The app detects it and writes `config/pulse3d.txt`. Surround and clarity still need the VB-CABLE route.
