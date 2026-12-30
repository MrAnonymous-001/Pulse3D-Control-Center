import QtQuick
import QtQuick.Controls.Basic
import ".."

AbstractButton {
    id: link
    padding: 0

    contentItem: Strong {
        text: link.text
        color: Theme.accent
        font.underline: link.visualFocus
    }

    HoverHandler {
        cursorShape: Qt.PointingHandCursor
    }
}
