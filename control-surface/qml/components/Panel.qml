import QtQuick
import QtQuick.Layouts
import ".."

Rectangle {
    id: panel

    property string title: ""
    property string hint: ""
    property string linkText: ""
    property bool lit: false
    default property alias content: body.data

    signal linkClicked

    radius: 18
    border.color: lit ? Theme.accent : Theme.line
    implicitHeight: column.implicitHeight + 36
    Layout.fillWidth: true
    Layout.preferredWidth: 100
    Layout.alignment: Qt.AlignTop

    gradient: Gradient {
        GradientStop {
            position: 0
            color: "#12ffffff"
        }
        GradientStop {
            position: 1
            color: "#06ffffff"
        }
    }

    ColumnLayout {
        id: column
        anchors {
            left: parent.left
            right: parent.right
            top: parent.top
            margins: 18
        }
        spacing: 14

        RowLayout {
            visible: panel.title !== ""
            spacing: 10
            Layout.fillWidth: true

            AppText {
                text: panel.title
                font.family: Theme.display
                font.weight: Font.DemiBold
                elide: Text.ElideRight
                Layout.fillWidth: true
            }
            Hint {
                text: panel.hint
                visible: text !== ""
                Layout.fillWidth: false
                Layout.maximumWidth: panel.width * 0.6
            }
            LinkText {
                text: panel.linkText
                visible: text !== ""
                onClicked: panel.linkClicked()
            }
        }

        ColumnLayout {
            id: body
            spacing: 14
            Layout.fillWidth: true
        }
    }
}
