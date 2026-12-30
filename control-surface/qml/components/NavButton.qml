import QtQuick
import QtQuick.Controls.Basic
import QtQuick.Layouts
import ".."

AbstractButton {
    id: nav
    property bool on: false
    property bool compact: false
    property string iconPath

    Layout.fillWidth: true
    implicitHeight: 38
    Accessible.name: text

    contentItem: Item {
        Icon {
            id: glyph
            x: nav.compact ? (parent.width - width) / 2 : 12
            anchors.verticalCenter: parent.verticalCenter
            path: nav.iconPath
            color: label.color
        }
        AppText {
            id: label
            visible: !nav.compact
            anchors {
                left: glyph.right
                leftMargin: 12
                verticalCenter: parent.verticalCenter
            }
            text: nav.text
            color: nav.on || nav.hovered ? Theme.text : Theme.muted
        }
    }

    background: Rectangle {
        radius: 11
        color: nav.hovered && !nav.on ? Theme.glass : "transparent"
        border.width: nav.visualFocus ? 2 : 0
        border.color: Theme.accent

        Rectangle {
            anchors.fill: parent
            visible: nav.on
            radius: 11
            gradient: Gradient {
                orientation: Gradient.Horizontal
                GradientStop {
                    position: 0
                    color: Theme.tint(Theme.accent, 0.3)
                }
                GradientStop {
                    position: 1
                    color: Theme.tint(Theme.accent, 0)
                }
            }
        }
        Rectangle {
            visible: nav.on
            width: 2
            height: parent.height - 12
            anchors.verticalCenter: parent.verticalCenter
            color: Theme.accent
        }
    }

    HoverHandler {
        cursorShape: Qt.PointingHandCursor
    }
}
