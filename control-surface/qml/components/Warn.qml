import QtQuick
import QtQuick.Layouts
import ".."

Rectangle {
    id: box
    property alias text: label.text
    // Room kept free on the right for a control laid over the box.
    property int trailing: 0

    color: "#1affaa3c"
    border.color: "#40ffaa3c"
    radius: 10
    implicitHeight: label.implicitHeight + 16
    Layout.fillWidth: true

    AppText {
        id: label
        anchors {
            left: parent.left
            right: parent.right
            verticalCenter: parent.verticalCenter
            margins: 12
            rightMargin: 12 + box.trailing
        }
        color: Theme.warning
        font.pixelSize: 12
        wrapMode: Text.Wrap
    }
}
