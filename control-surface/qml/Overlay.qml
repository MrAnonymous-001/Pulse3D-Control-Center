import QtQuick
import QtQuick.Window

// Click-through banner that never takes focus, shown for headset buttons.
Window {
    id: overlay

    property alias content: card

    function flash(title, detail) {
        heading.text = title;
        body.text = detail;
        visible = true;
        pop.restart();
    }

    width: 380
    height: 100
    x: Screen.virtualX + (Screen.width - width) / 2
    y: Screen.virtualY + Screen.height / 20
    color: "transparent"
    flags: Qt.FramelessWindowHint | Qt.WindowStaysOnTopHint | Qt.Tool | Qt.WindowTransparentForInput | Qt.WindowDoesNotAcceptFocus
    title: "PULSE 3D overlay"
    visible: false

    Rectangle {
        id: card
        property real lift: 0

        x: 10
        y: 10 + lift
        width: parent.width - 20
        height: parent.height - 20
        radius: 16
        color: "#e60d0a18"
        border.color: "#b26bff"
        opacity: 0

        Column {
            anchors.centerIn: parent
            width: parent.width - 24

            Text {
                id: heading
                width: parent.width
                horizontalAlignment: Text.AlignHCenter
                color: "#22e6ff"
                font.family: Theme.sans
                font.pixelSize: 13
                font.weight: Font.Bold
                font.letterSpacing: 4.5
                textFormat: Text.PlainText
            }
            Text {
                id: body
                width: parent.width
                horizontalAlignment: Text.AlignHCenter
                color: "#ffffff"
                font.family: Theme.sans
                font.pixelSize: 20
                font.weight: Font.Bold
                elide: Text.ElideRight
                textFormat: Text.PlainText
            }
        }
    }

    SequentialAnimation {
        id: pop

        PropertyAction {
            target: card
            property: "lift"
            value: -8
        }
        PropertyAction {
            target: card
            property: "opacity"
            value: 0
        }
        ParallelAnimation {
            NumberAnimation {
                target: card
                property: "opacity"
                to: 1
                duration: 190
            }
            NumberAnimation {
                target: card
                property: "lift"
                to: 0
                duration: 190
            }
        }
        PauseAnimation {
            duration: 1780
        }
        NumberAnimation {
            target: card
            property: "opacity"
            to: 0
            duration: 430
        }
        ScriptAction {
            script: overlay.visible = false
        }
    }
}
