import QtQuick
import QtQuick.Controls.Basic
import QtQuick.Layouts
import ".."

TextField {
    id: field
    color: Theme.text
    placeholderTextColor: Theme.muted
    selectionColor: Theme.accent
    font.family: Theme.sans
    font.pixelSize: 14
    leftPadding: 12
    rightPadding: 12
    selectByMouse: true
    maximumLength: 40
    Layout.fillWidth: true

    background: Rectangle {
        implicitHeight: 38
        implicitWidth: 120
        radius: 10
        color: Theme.field
        border.color: field.activeFocus ? Theme.accent : Theme.line
    }
}
