# Platform support

| Feature | Windows | Linux |
|---|---|---|
| Headset status and buttons | yes | yes (udev rule) |
| Equaliser and audio engine | yes (VB-CABLE) | needs a null sink visible to ALSA; unverified |
| Equalizer APO | yes | no |
| Per-app mixer | audio sessions | `pactl` |
| Per-app preset switching, key actions | yes | X11 only (`xdotool`) |
| Global shortcuts | yes | no; use desktop settings |
| Start at sign-in | registry | XDG autostart |

On Windows, follow the VB-CABLE steps: install it, then choose **CABLE Input** as Source and the headset
as output on the Setup page. If you quit unexpectedly, set the headset as the default output again.
