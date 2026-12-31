import QtQuick
import QtQuick.Controls.Basic
import QtQuick.Dialogs
import QtQuick.Layouts
import com.pulse3d.backend
import ".."
import "../components"

ColumnLayout {
    id: page

    readonly property var device: Store.snapshot.device
    property real buffered: 0
    property int dropouts: 0

    function hex(value) {
        return value.toString(16).padStart(4, "0");
    }

    readonly property string firmware: {
        const first = device.interfaces[0];
        return first ? (first.release >> 8) + "." + (first.release & 255).toString(16).padStart(2, "0") : "—";
    }
    readonly property string collections: device.interfaces.map(i => "MI_0" + i.interfaceNumber + " " + hex(i.usagePage) + ":" + hex(i.usage)).join("\n") || "—"

    spacing: 16

    Connections {
        target: Backend

        function onMeters(spectrum, output, mic, buffered, underruns) {
            // Ignore jitter so the line stays readable.
            if (Math.abs(page.buffered - buffered) > 2 || page.dropouts !== underruns) {
                page.buffered = buffered;
                page.dropouts = underruns;
            }
        }
    }

    Panel {
        title: "USB adapter"
        hint: "Read-only: nothing is ever written to it"

        GridLayout {
            columns: 2
            columnSpacing: 18
            rowSpacing: 6
            Layout.fillWidth: true

            Repeater {
                model: ["Adapter", page.device.dongle ? "Detected (054C:0D5E)" : "Not detected",
                    "Status channel", page.device.listening ? "Listening" : "Not open",
                    "Adapter firmware", page.firmware,
                    "HID collections", page.collections]

                AppText {
                    required property string modelData
                    required property int index
                    text: modelData
                    color: index % 2 === 0 ? Theme.muted : Theme.text
                    wrapMode: Text.Wrap
                    Layout.fillWidth: index % 2 === 1
                    Layout.alignment: Qt.AlignTop
                }
            }
        }
        Warn {
            text: page.device.error || ""
            visible: text !== ""
        }
    }

    Panel {
        title: "What the adapter allows"

        Repeater {
            model: [
                { ok: true, text: "Battery, charging, power, mic mute, volume and CHAT/GAME position are reported when they change" },
                { ok: false, text: "The PC can't request status, so values appear after the first change" },
                { ok: false, text: "Headset volume, sidetone, on-board EQ and hardware balance can't be set: the adapter rejected every write in published tests" },
                { ok: false, text: "The monitor button sends nothing to the PC" }
            ]

            RowLayout {
                required property var modelData
                spacing: 10
                Layout.fillWidth: true

                AppText {
                    text: parent.modelData.ok ? "✓" : "✕"
                    color: parent.modelData.ok ? Theme.good : Theme.bad
                    Layout.alignment: Qt.AlignTop
                }
                AppText {
                    text: parent.modelData.text
                    wrapMode: Text.Wrap
                    Layout.fillWidth: true
                }
            }
        }
    }

    Panel {
        title: "Audio diagnostics"

        Repeater {
            model: Store.snapshot.engine.detail

            AppText {
                required property string modelData
                text: modelData
                wrapMode: Text.Wrap
                Layout.fillWidth: true
            }
        }
        Hint {
            text: "App buffer " + page.buffered.toFixed(0) + " ms (the system and the wireless link add more) · dropouts " + page.dropouts
        }
        RowLayout {
            spacing: 10
            AppButton {
                text: "Show report"
                ghost: true
                onClicked: Store.run("diagnostics", {}, text => Store.report = text)
            }
            AppButton {
                text: "Export…"
                ghost: true
                onClicked: saver.open()
            }
        }
        Rectangle {
            visible: Store.report !== ""
            color: "#07080e"
            radius: 10
            implicitHeight: Math.min(body.implicitHeight + 24, 320)
            Layout.fillWidth: true

            Flickable {
                anchors {
                    fill: parent
                    margins: 12
                }
                clip: true
                contentWidth: width
                contentHeight: body.implicitHeight
                ScrollBar.vertical: ScrollBar {}

                TextEdit {
                    id: body
                    width: parent.width
                    text: Store.report
                    textFormat: TextEdit.PlainText
                    readOnly: true
                    selectByMouse: true
                    wrapMode: TextEdit.Wrap
                    color: Theme.text
                    selectionColor: Theme.accent
                    font.family: "monospace"
                    font.pixelSize: 11
                }
            }
        }
    }

    FileDialog {
        id: saver
        fileMode: FileDialog.SaveFile
        defaultSuffix: "txt"
        nameFilters: ["Text (*.txt)"]
        onAccepted: Store.run("export_diagnostics", { path: Backend.localPath(selectedFile) })
    }
}
