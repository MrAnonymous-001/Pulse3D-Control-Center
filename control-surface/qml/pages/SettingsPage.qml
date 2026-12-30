import QtQuick
import QtQuick.Controls.Basic
import QtQuick.Dialogs
import QtQuick.Layouts
import ".."
import "../components"

Columns {
    id: page

    readonly property var settings: Store.settings
    readonly property var accents: ["#7c6cff", "#2fb8ff", "#21d4a3", "#ff5c8a", "#ff8a3d"]

    Stack {
        Panel {
            title: "Appearance"

            Row {
                spacing: 10

                Repeater {
                    model: page.accents

                    AbstractButton {
                        required property string modelData
                        width: 30
                        height: 30
                        Accessible.name: "Accent " + modelData
                        onClicked: Store.setPrefs({ accent: modelData })

                        background: Rectangle {
                            radius: 15
                            color: parent.modelData
                            border.width: page.settings.accent === parent.modelData ? 3 : parent.visualFocus ? 1 : 0
                            border.color: "#ffffff"
                        }
                        HoverHandler {
                            cursorShape: Qt.PointingHandCursor
                        }
                    }
                }
                AppButton {
                    text: "Custom…"
                    ghost: true
                    onClicked: {
                        picker.selectedColor = page.settings.accent;
                        picker.open();
                    }
                }
            }
        }
        Panel {
            title: "Battery reminder"

            ValueSlider {
                label: "Remind me at"
                from: 0
                to: 90
                step: 10
                value: page.settings.batteryAlert
                format: v => v ? v + "%" : "Off"
                onEdited: v => Store.setPrefs({ batteryAlert: Math.round(v) })
            }
            Hint {
                text: "The headset reports battery in 10% steps."
            }
        }
        Panel {
            title: "About"

            AppText {
                text: "Version " + Store.snapshot.version
            }
            Hint {
                text: "Independent project, not made or endorsed by Sony. This build has no automatic updater; install newer builds over it and your settings are kept."
            }
        }
    }

    Stack {
        Panel {
            title: "Behaviour"

            Toggle {
                label: Store.windows ? "Start with Windows" : "Start at sign-in"
                checked: Store.snapshot.autostart
                onToggled: v => Store.run("set_autostart", { enabled: v })
            }
            Toggle {
                label: "Close to system tray"
                checked: page.settings.closeToTray
                onToggled: v => Store.setPrefs({ closeToTray: v })
            }
            Toggle {
                label: "Global shortcuts"
                note: Store.windows ? "" : "On Linux, bind keys in your desktop settings"
                enabled: Store.windows
                checked: Store.windows && page.settings.shortcuts
                onToggled: v => Store.setPrefs({ shortcuts: v })
            }
        }
        Panel {
            title: "Shortcuts"
            visible: Store.windows

            GridLayout {
                columns: 2
                columnSpacing: 18
                rowSpacing: 6

                Repeater {
                    model: ["Ctrl+Alt+E", "Bypass effects", "Ctrl+Alt+P", "Next preset", "Ctrl+Alt+M", "Mute processed mic",
                        "Ctrl+Alt+PageDown", "Balance toward game", "Ctrl+Alt+PageUp", "Balance toward chat"]

                    AppText {
                        required property string modelData
                        required property int index
                        text: modelData
                        color: index % 2 === 0 ? Theme.muted : Theme.text
                    }
                }
            }
        }
    }

    ColorDialog {
        id: picker
        onAccepted: Store.setPrefs({ accent: selectedColor.toString() })
    }
}
