import QtQuick
import QtQuick.Layouts
import com.pulse3d.backend
import ".."

Rectangle {
    id: meter
    property real level: 0
    readonly property real db: 20 * Math.log(Math.max(level, 1e-4)) / Math.LN10

    implicitHeight: 22
    Layout.fillWidth: true
    radius: 8
    color: Theme.well
    Accessible.name: "Microphone level " + Math.round(db) + " dBFS"

    Connections {
        target: Backend

        function onMeters(spectrum, output, mic, buffered, underruns) {
            meter.level = Math.max(mic, meter.level * 0.85);
        }
    }

    Rectangle {
        height: parent.height
        width: Math.max(0, (meter.db + 60) / 60) * parent.width
        visible: width > 0
        radius: 8
        gradient: Gradient {
            orientation: Gradient.Horizontal
            GradientStop {
                position: 0
                color: Theme.good
            }
            GradientStop {
                position: 1
                color: Theme.accent
            }
        }
    }

    AppText {
        anchors {
            right: parent.right
            rightMargin: 8
            verticalCenter: parent.verticalCenter
        }
        font.pixelSize: 11
        text: meter.db <= -60 ? "silent" : meter.db.toFixed(0) + " dBFS"
    }
}
