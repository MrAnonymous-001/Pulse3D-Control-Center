import QtQuick
import QtQuick.Layouts
import ".."
import "../components"

Columns {
    id: page

    readonly property var headset: Store.snapshot.headset
    readonly property var engine: Store.snapshot.engine
    readonly property var routing: Store.settings.routing
    // Only a fresh report from a headset that is on counts.
    readonly property var live: {
        const seen = Store.snapshot.device.live;
        return seen && seen.status.headsetOn ? seen.status : null;
    }

    Panel {
        Centerpiece {
            active: page.engine.outputRunning
            Layout.alignment: Qt.AlignHCenter
        }
        AppText {
            text: page.headset.title
            font.family: Theme.display
            font.weight: Font.DemiBold
            font.pixelSize: 21
            horizontalAlignment: Text.AlignHCenter
            wrapMode: Text.Wrap
            Layout.fillWidth: true
        }
        Hint {
            text: page.headset.sub
            horizontalAlignment: Text.AlignHCenter
        }
        SpectrumBars {}
    }

    Stack {
        Panel {
            RowLayout {
                spacing: 12
                Layout.fillWidth: true

                Stat {
                    label: "Battery"
                    value: page.headset.battery
                    note: page.headset.batteryNote
                }
                Stat {
                    label: "Headset volume"
                    value: page.live ? page.live.volume + "%" : "—"
                    note: "Set on the headset"
                }
                Stat {
                    label: "Headset mic"
                    value: page.live ? (page.live.micMuted ? "Muted" : "Live") : "—"
                    note: "Mute button state"
                }
            }
        }
        Panel {
            title: "Audio processing"
            hint: page.engine.outputRunning ? "Running" : page.routing.engineOn ? "Waiting" : "Off"

            Toggle {
                label: "Enhance audio"
                note: "Routes your virtual cable through the effects into the headset"
                checked: page.routing.engineOn
                onToggled: value => Store.patchRouting({ engineOn: value })
            }
            Toggle {
                label: "Bypass effects"
                note: Store.windows ? "Compare with the original sound (Ctrl+Alt+E)" : "Compare with the original sound"
                checked: Store.settings.params.bypass
                onToggled: value => Store.patchParams({ bypass: value })
            }
            Warn {
                text: page.engine.outputError || ""
                visible: text !== ""
            }
        }
        Panel {
            title: "Preset"
            PresetChips {}
        }
    }
}
