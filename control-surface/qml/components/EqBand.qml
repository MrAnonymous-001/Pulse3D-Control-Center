import QtQuick
import QtQuick.Layouts
import ".."

ColumnLayout {
    id: band

    property string label
    property real gain: 0

    signal edited(real value)

    spacing: 8
    Layout.fillWidth: true
    Layout.preferredWidth: 1

    Hint {
        text: (slider.value > 0 ? "+" : "") + slider.value.toFixed(1)
        horizontalAlignment: Text.AlignHCenter
    }
    AccentSlider {
        id: slider
        orientation: Qt.Vertical
        from: -12
        to: 12
        stepSize: 0.5
        current: band.gain
        Layout.alignment: Qt.AlignHCenter
        Accessible.name: band.label + " Hz"
        onMoved: band.edited(value)
    }
    Hint {
        text: band.label
        horizontalAlignment: Text.AlignHCenter
    }
}
