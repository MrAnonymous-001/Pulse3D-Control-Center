import QtQuick
import QtQuick.Layouts
import ".."

// The whole row is the switch. `checked` follows the service; a click only asks.
Item {
    id: toggle

    property string label
    property string note: ""
    property bool checked: false

    signal toggled(bool value)

    implicitHeight: row.implicitHeight
    implicitWidth: row.implicitWidth
    opacity: enabled ? 1 : 0.45
    Layout.fillWidth: true
    activeFocusOnTab: true
    Keys.onSpacePressed: toggled(!checked)
    Accessible.role: Accessible.CheckBox
    Accessible.name: label
    Accessible.checked: checked
    Accessible.onPressAction: toggled(!checked)

    RowLayout {
        id: row
        anchors {
            left: parent.left
            right: parent.right
        }
        spacing: 16

        ColumnLayout {
            spacing: 2
            Layout.fillWidth: true

            Strong {
                text: toggle.label
                wrapMode: Text.Wrap
                Layout.fillWidth: true
            }
            Hint {
                text: toggle.note
                visible: text !== ""
            }
        }

        Rectangle {
            implicitWidth: 40
            implicitHeight: 22
            radius: 11
            color: toggle.checked ? Theme.accent : "#30334a"
            border.width: toggle.activeFocus ? 2 : 0
            border.color: Theme.text

            Rectangle {
                width: 16
                height: 16
                radius: 8
                y: 3
                x: toggle.checked ? 21 : 3
                Behavior on x {
                    NumberAnimation {
                        duration: 200
                        easing.type: Easing.OutBack
                    }
                }
            }
        }
    }

    MouseArea {
        anchors.fill: parent
        cursorShape: Qt.PointingHandCursor
        onClicked: toggle.toggled(!toggle.checked)
    }
}
