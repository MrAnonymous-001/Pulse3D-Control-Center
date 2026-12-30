import QtQuick
import QtQuick.Controls.Basic
import ".."

AbstractButton {
    id: chip
    property bool on: false

    leftPadding: 14
    rightPadding: 14
    topPadding: 6
    bottomPadding: 6

    contentItem: Strong {
        text: chip.text
        font.pixelSize: 12
        font.capitalization: Font.Capitalize
        horizontalAlignment: Text.AlignHCenter
        elide: Text.ElideRight
    }

    background: Rectangle {
        radius: height / 2
        color: chip.on ? Theme.accent : Theme.glass
        border.width: chip.visualFocus ? 2 : 1
        border.color: chip.visualFocus ? Theme.text : chip.hovered ? Theme.accent : chip.on ? "transparent" : Theme.line
    }

    HoverHandler {
        cursorShape: Qt.PointingHandCursor
    }
}
