import QtQuick
import QtQuick.Controls.Basic
import ".."

// `current` is what the service holds. It is ignored while the handle is held.
Slider {
    id: slider

    property real current: 0

    snapMode: Slider.SnapAlways
    implicitWidth: orientation === Qt.Vertical ? 22 : 120
    implicitHeight: orientation === Qt.Vertical ? 190 : 22
    padding: 3

    function sync() {
        if (!pressed)
            value = current;
    }

    onCurrentChanged: sync()
    onFromChanged: sync()
    onToChanged: sync()
    Component.onCompleted: sync()

    background: Rectangle {
        readonly property bool flat: slider.orientation === Qt.Horizontal

        x: slider.leftPadding + (flat ? 0 : (slider.availableWidth - width) / 2)
        y: slider.topPadding + (flat ? (slider.availableHeight - height) / 2 : 0)
        width: flat ? slider.availableWidth : 5
        height: flat ? 5 : slider.availableHeight
        radius: 3
        color: Theme.track

        Rectangle {
            radius: 3
            color: Theme.accent
            y: parent.flat ? 0 : slider.visualPosition * parent.height
            width: parent.flat ? slider.visualPosition * parent.width : parent.width
            height: parent.flat ? parent.height : (1 - slider.visualPosition) * parent.height
        }
    }

    handle: Rectangle {
        readonly property bool flat: slider.orientation === Qt.Horizontal

        x: slider.leftPadding + (flat ? slider.visualPosition * (slider.availableWidth - width) : (slider.availableWidth - width) / 2)
        y: slider.topPadding + (flat ? (slider.availableHeight - height) / 2 : slider.visualPosition * (slider.availableHeight - height))
        width: 15
        height: 15
        radius: 8

        Rectangle {
            anchors.centerIn: parent
            width: 23
            height: 23
            radius: 12
            z: -1
            color: Theme.tint(Theme.accent, slider.visualFocus || slider.pressed ? 0.6 : 0.35)
        }
    }
}
