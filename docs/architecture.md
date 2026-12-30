# Architecture

```mermaid
graph TD
  UI[control-surface: QML] --> B[p3d-console: cxx-qt bridge]
  B -- in process --> D[p3d-daemon]
  D --> C[p3d-core]
  D --> E[p3d-engine]
  D --> P[p3d-platform]
  E --> C
```

- The desktop app embeds the service; on exit it restores app volumes and saves. The `p3d-daemon` binary offers the same requests over stdio.
- `p3d-core` stays free of operating system calls so it can be tested anywhere.
- A lock file in the settings folder prevents a second daemon.
- The HID listener only reads; it never writes to the device.
