import QtQuick
import QtQuick.Layouts
import QtQuick.Window
import ".."
import "../components"

ColumnLayout {
    id: page

    readonly property var settings: Store.settings
    readonly property bool narrow: Window.window ? Window.window.compact : false

    spacing: 16

    Timer {
        interval: 1000
        repeat: true
        triggeredOnStart: true
        running: page.Window.window ? page.Window.window.visible : false
        onTriggered: Store.loadMixer()
    }

    Panel {
        title: "Game / chat balance"

        Toggle {
            label: "Software mixer"
            note: "Controls each app's volume; your original levels come back when off"
            checked: page.settings.mixerOn
            onToggled: v => Store.setPrefs({ mixerOn: v })
        }
        ColumnLayout {
            opacity: page.settings.mixerOn ? 1 : 0.5
            spacing: 6
            Layout.fillWidth: true

            RowLayout {
                Layout.fillWidth: true
                Strong {
                    text: "Game " + Math.round(Math.min(1, (80 - page.settings.balance) / 40) * 100) + "%"
                    Layout.fillWidth: true
                }
                Strong {
                    text: "Chat " + Math.round(Math.min(1, page.settings.balance / 40) * 100) + "%"
                }
            }
            ValueSlider {
                label: "Balance"
                from: 0
                to: 80
                step: 5
                value: page.settings.balance
                format: v => v === 40 ? "Centre" : v < 40 ? "Favour game" : "Favour chat"
                onEdited: v => Store.setPrefs({ balance: Math.round(v) })
            }
        }
        Hint {
            text: "Choose what the headset buttons do on the Buttons page." + (Store.windows ? " Ctrl+Alt+PageUp / PageDown also move this balance." : "")
        }
    }

    Panel {
        title: "Applications"
        hint: "Apps appear once they've opened audio"

        Warn {
            text: Store.mixerError
            visible: text !== ""
        }
        Hint {
            text: "No application is using audio right now."
            visible: Store.mixerLoaded && Store.mixerApps.length === 0
        }
        Repeater {
            model: Store.mixerApps.length

            ColumnLayout {
                id: entry
                required property int index
                readonly property var app: Store.mixerApps[index] || ({ exe: "", role: "game", level: 0 })

                spacing: 12
                Layout.fillWidth: true

                Rectangle {
                    implicitHeight: 1
                    color: Theme.line
                    Layout.fillWidth: true
                }
                GridLayout {
                    columns: page.narrow ? 1 : 3
                    columnSpacing: 16
                    rowSpacing: 8
                    Layout.fillWidth: true

                    Strong {
                        text: entry.app.exe.replace(/\.exe$/, "")
                        font.pixelSize: 14
                        elide: Text.ElideRight
                        Layout.fillWidth: true
                        Layout.preferredWidth: 110
                    }
                    Row {
                        spacing: 8
                        Repeater {
                            model: ["game", "chat", "other"]

                            Chip {
                                required property string modelData
                                text: modelData
                                on: entry.app.role === modelData
                                onClicked: Store.setApp(entry.app.exe, "role", modelData, "role")
                            }
                        }
                    }
                    ValueSlider {
                        label: "Level"
                        from: 0
                        to: 1
                        step: 0.01
                        value: entry.app.level
                        format: Format.pct
                        Layout.preferredWidth: 200
                        onEdited: v => Store.setApp(entry.app.exe, "level", v, "level")
                    }
                }
            }
        }
        Hint {
            text: "Move any slider to switch the mixer on. Apps count as game unless they are known chat apps."
            visible: !page.settings.mixerOn
        }
    }
}
