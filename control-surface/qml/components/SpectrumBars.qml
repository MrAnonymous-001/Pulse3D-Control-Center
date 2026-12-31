import QtQuick
import QtQuick.Layouts
import com.pulse3d.backend
import ".."

Item {
    id: root

    implicitHeight: 110
    Layout.fillWidth: true
    Accessible.name: "Output spectrum"

    Repeater {
        id: bars
        model: 48

        Rectangle {
            required property int index
            property real level: 0
            readonly property real slot: root.width / 48

            x: index * slot + slot * 0.18
            y: root.height - height
            width: slot * 0.64
            height: Math.max(2, level * root.height)
            radius: 3
            gradient: Gradient {
                GradientStop {
                    position: 0
                    color: Theme.accent
                }
                GradientStop {
                    position: 1
                    color: Theme.tint(Theme.accent, 0.19)
                }
            }
        }
    }

    Connections {
        target: Backend

        function onMeters(spectrum, output, mic, buffered, underruns) {
            for (let i = 0; i < bars.count; i++) {
                const bar = bars.itemAt(i);
                bar.level = Math.max(spectrum[i] || 0, bar.level * 0.82);
            }
        }
    }
}
