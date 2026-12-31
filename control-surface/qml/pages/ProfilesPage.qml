import QtCore
import QtQuick
import QtQuick.Dialogs
import QtQuick.Layouts
import com.pulse3d.backend
import ".."
import "../components"

ColumnLayout {
    id: page

    readonly property var settings: Store.settings
    readonly property url suggested: StandardPaths.writableLocation(StandardPaths.DocumentsLocation) + "/pulse3d-presets.json"

    spacing: 16

    Panel {
        title: "Save what you're hearing"

        NameAdd {
            placeholder: "New preset name"
            onAdded: name => Store.act({ type: "savePreset", name: name })
        }
        RowLayout {
            spacing: 10
            Layout.fillWidth: true

            AppButton {
                text: "Export…"
                ghost: true
                // Ask first, so "nothing to export" shows before a dialog opens.
                onClicked: Store.run("export_presets", {}, () => saver.open())
            }
            AppButton {
                text: "Import…"
                ghost: true
                onClicked: loader.open()
            }
            Hint {
                text: Store.importMessage
            }
        }
    }

    Panel {
        title: "Per-game profiles"

        Toggle {
            label: "Switch automatically"
            note: "Applies a preset when its program is in the foreground"
            checked: page.settings.autoSwitch
            onToggled: v => Store.setPrefs({ autoSwitch: v })
        }
        Repeater {
            model: page.settings.presets.length

            RowLayout {
                id: entry
                required property int index
                readonly property var preset: page.settings.presets[index] || ({ name: "", apps: [], builtin: true })
                readonly property string saved: preset.apps.join(", ")

                function commit() {
                    if (apps.text !== saved)
                        Store.act({ type: "presetApps", name: preset.name, apps: apps.text.split(",") });
                }

                onSavedChanged: apps.text = saved
                Component.onDestruction: commit()

                spacing: 12
                Layout.fillWidth: true

                Item {
                    implicitWidth: 130
                    implicitHeight: chip.implicitHeight

                    Chip {
                        id: chip
                        width: Math.min(implicitWidth, parent.width)
                        text: entry.preset.name
                        on: entry.preset.name === page.settings.preset
                        onClicked: Store.act({ type: "preset", name: entry.preset.name })
                    }
                }
                TextBox {
                    id: apps
                    maximumLength: 400
                    placeholderText: Store.windows ? "Programs, e.g. eldenring.exe, cs2.exe" : "Programs, e.g. eldenring.exe, cs2"
                    Accessible.name: "Programs for " + entry.preset.name
                    Component.onCompleted: text = entry.saved
                    onEditingFinished: entry.commit()
                }
                Item {
                    implicitWidth: 60
                    implicitHeight: remove.implicitHeight

                    LinkText {
                        id: remove
                        text: "Delete"
                        visible: !entry.preset.builtin
                        onClicked: Store.act({ type: "deletePreset", name: entry.preset.name })
                    }
                }
            }
        }
    }

    FileDialog {
        id: saver
        fileMode: FileDialog.SaveFile
        defaultSuffix: "json"
        currentFile: page.suggested
        nameFilters: ["Presets (*.json)"]
        onAccepted: Store.run("export_presets_to", { path: Backend.localPath(selectedFile) })
    }
    FileDialog {
        id: loader
        nameFilters: ["Presets (*.json)"]
        onAccepted: Store.run("import_presets_from", { path: Backend.localPath(selectedFile) }, count => Store.importMessage = "Imported " + count + " preset(s)")
    }
}
