import QtQuick
import QtQuick.Layouts
import ".."

ColumnLayout {
    id: root

    property string label
    property real value: 0
    property real from: 0
    property real to: 1
    property real step: 1
    property var format: v => v.toString()

    signal edited(real value)

    spacing: 6
    Layout.fillWidth: true

    RowLayout {
        Layout.fillWidth: true

        Strong {
            text: root.label
            Layout.fillWidth: true
        }
        Hint {
            text: root.format(slider.value)
            Layout.fillWidth: false
        }
    }

    AccentSlider {
        id: slider
        from: root.from
        to: root.to
        stepSize: root.step
        current: root.value
        Layout.fillWidth: true
        Accessible.name: root.label
        onMoved: root.edited(value)
    }
}
