# PULSE 3D Control Center

Unofficial companion app for the Sony PULSE 3D wireless headset (CFI-ZWH1, USB adapter `054C:0D5E`).
Not made or endorsed by Sony. **Not yet tested with a real headset.**

A Qt Quick (QML) window over a Rust service that does the audio and device work.

## Checkout 

<p align="center">
  <img src="docs/media/home.png" alt="Home" width="85%">
</p>

<p align="center">
  <img src="docs/media/settings.png" alt="Settings" width="85%">
</p>

## Build and run

You need Rust 1.89+ and Qt 6.4+.

```sh
# Arch
sudo pacman -S qt6-base qt6-declarative alsa-lib systemd-libs pkgconf libpulse xdotool
# Debian / Ubuntu
sudo apt install qt6-base-dev qt6-declarative-dev libasound2-dev libudev-dev pkg-config pulseaudio-utils xdotool \
  qml6-module-qtcore qml6-module-qtqml-workerscript qml6-module-qtquick qml6-module-qtquick-window \
  qml6-module-qtquick-controls qml6-module-qtquick-templates qml6-module-qtquick-layouts \
  qml6-module-qtquick-dialogs qml6-module-qtquick-shapes qml6-module-qt-labs-platform \
  qml6-module-qt-labs-folderlistmodel
# Both: let your user read the headset
sudo cp platform/linux/70-pulse3d.rules /etc/udev/rules.d/ && sudo udevadm control --reload

cargo run --release -p p3d-console
```

On Windows, install the MSVC build tools and Qt 6 (MSVC), and put Qt's `bin` folder on `PATH`.

Test with `cargo t && cargo lint`. Package with `cargo build --release && python scripts/package.py`
(Windows installer via NSIS, or a Linux tarball, in `dist/`).

## Set up audio processing (Windows)

1. Install [VB-CABLE](https://vb-audio.com/Cable/) and reboot.
2. On Setup, choose Source = CABLE Input and Headset output = your headset.
3. On Home, turn on **Enhance audio**. CABLE Input is the default output while it runs.

For 7.1 surround, configure CABLE Input as 7.1 in the classic Sound control panel. Sending the processed
microphone to chat apps needs a second cable (VB-Audio A+B). If the app is killed, set your headset
as the default output again.

For the equaliser without VB-CABLE, install Equalizer APO, tick the headset in its Configurator and
restart. Surround and clarity still need VB-CABLE.

## First-run checklist

| Do this | Expected |
|---|---|
| Plug in the adapter | Home shows "Adapter connected" |
| Press headset volume | Battery, volume and mic state appear |
| Press CHAT, then GAME | The matching card on Buttons lights up (else use Swap) |
| Turn on Enhance audio and change the EQ | Sound changes without restarting apps |
| Setup: Test left / right | A beep on the correct side |
| Device: Export report | Send this file if anything above fails |

The adapter only reports status. Headset volume, sidetone, on-board EQ and hardware chat/game balance
cannot be set from the PC. Settings and `app.log` live in `%APPDATA%\local.pulse3d.control` on Windows
and `~/.config/pulse3d-control` on Linux.

## Layout

| Path | Contents |
|---|---|
| `crates/p3d-core` | DSP, mixer, settings, protocol decoder |
| `crates/p3d-platform` | Windows and Linux code |
| `crates/p3d-engine` | Audio streams and the read-only HID listener |
| `crates/p3d-daemon` | The service and its JSON interface |
| `crates/p3d-console` | Desktop app: the cxx-qt bridge |
| `control-surface` | QML interface, fonts and icons |

More in [architecture](docs/architecture.md), [IPC](docs/ipc.md) and [platforms](docs/platforms.md).

## License

GPL-3.0-or-later. Copyright (C) 2026 Plaksh Sharma. See [LICENSE](LICENSE).

The device protocol comes from community captures: medinpiranej/headset-stats,
Matheus-Gomez/pulse3d-control and Ashraf-Obay/pulse3d-battery.
