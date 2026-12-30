import QtQuick
import QtQuick.Controls.Basic
import ".."

AbstractButton {
    id: button
    property bool ghost: false

    leftPadding: 16
    rightPadding: 16
    topPadding: 8
    bottomPadding: 8
    opacity: enabled ? 1 : 0.4

    contentItem: Strong {
        text: button.text
        horizontalAlignment: Text.AlignHCenter
    }

    background: Rectangle {
        radius: 10
        color: button.ghost ? Theme.glass : Theme.accent
        border.width: button.visualFocus ? 2 : 1
        border.color: button.visualFocus ? Theme.text : !button.ghost ? "transparent" : button.hovered ? Theme.accent : Theme.line
    }

    HoverHandler {
        cursorShape: Qt.PointingHandCursor
    }
}
