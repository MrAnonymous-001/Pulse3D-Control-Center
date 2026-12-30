import QtQuick
import QtQuick.Layouts
import ".."
import "../components"

Columns {
    id: page

    readonly property var mic: Store.settings.mic
    readonly property var routing: Store.settings.routing
    readonly property var engine: Store.snapshot.engine

    Panel {
        title: "Input"
        hint: page.engine.micRunning ? "Running" : page.routing.micOn ? "Waiting" : "Off"

        Toggle {
            label: "Process microphone"
            checked: page.routing.micOn
            onToggled: v => Store.patchRouting({ micOn: v })
        }
        LevelMeter {}
        Warn {
            text: page.engine.micError || ""
            visible: text !== ""
        }
        Toggle {
            label: "Mute processed mic"
            note: Store.windows ? "Ctrl+Alt+M" : ""
            checked: Store.snapshot.micMuted
            onToggled: v => Store.act({ type: "micMute", muted: v })
        }
        Toggle {
            label: "Hear yourself"
            note: "Software monitoring has a short delay; the headset's own monitor button does not"
            checked: page.mic.monitor
            onToggled: v => Store.patchMic({ monitor: v })
        }
        ValueSlider {
            label: "Monitor level"
            from: 0
            to: 1
            step: 0.05
            value: page.mic.monitorLevel
            format: Format.pct
            onEdited: v => Store.patchMic({ monitorLevel: v })
        }
        Hint {
            visible: !page.routing.micOutput
            text: "To let Discord or games hear the processed voice, pick a second virtual cable on the Setup page."
        }
    }

    Stack {
        Panel {
            title: "Processing"

            ValueSlider {
                label: "Gain"
                from: -12
                to: 24
                step: 0.5
                value: page.mic.gain
                format: Format.dB
                onEdited: v => Store.patchMic({ gain: v })
            }
            Toggle {
                label: "Noise suppression"
                note: "RNNoise, adds about 10 ms"
                checked: page.mic.suppression
                onToggled: v => Store.patchMic({ suppression: v })
            }
            Toggle {
                label: "Noise gate"
                checked: page.mic.gate
                onToggled: v => Store.patchMic({ gate: v })
            }
            ValueSlider {
                label: "Gate opens above"
                from: -80
                to: -10
                value: page.mic.gateThreshold
                format: v => v + " dBFS"
                onEdited: v => Store.patchMic({ gateThreshold: v })
            }
            ValueSlider {
                label: "Voice enhancement"
                from: 0
                to: 1
                step: 0.05
                value: page.mic.voice
                format: Format.pct
                onEdited: v => Store.patchMic({ voice: v })
            }
        }
        Panel {
            title: "Mic profiles"

            Flow {
                spacing: 8
                Layout.fillWidth: true

                Repeater {
                    model: Store.settings.micProfiles.length

                    Chip {
                        required property int index
                        readonly property var profile: Store.settings.micProfiles[index] || ({ name: "" })
                        text: profile.name
                        onClicked: Store.act({ type: "micProfile", name: profile.name })
                    }
                }
            }
            NameAdd {
                placeholder: "Save current settings as…"
                onAdded: name => Store.act({ type: "saveMicProfile", name: name })
            }
        }
    }
}
