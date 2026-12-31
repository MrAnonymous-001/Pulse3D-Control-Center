# IPC protocol

One JSON object per line.

Request: `{"id": 1, "method": "act", "params": {"action": {"type": "preset", "name": "Movie"}}}`
Reply: `{"id": 1, "ok": null}` or `{"id": 1, "error": "..."}`
Events: `{"event": "changed"}`, `{"event": "show"}`, `{"event": "banner", "title": "...", "detail": "..."}`

Methods: `snapshot`, `meters`, `devices`, `mixer_apps`, `act`, `test_tone` (`channel`),
`test_button` (`chat`), `set_autostart` (`enabled`, `command`), `export_presets`,
`import_presets` (`text`), `diagnostics`, `open_link` (`which`).

The desktop app also uses `export_presets_to`, `import_presets_from` and `export_diagnostics` (`path`).

Actions are defined in `p3d-core/src/control/action.rs` and built in `control-surface/qml`.
