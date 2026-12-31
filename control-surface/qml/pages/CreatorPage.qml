import QtQuick
import QtQuick.Layouts
import QtQuick.Shapes
import QtQuick.Window
import ".."
import "../components"

Rectangle {
    id: card

    readonly property string tag: "KIRMADA"
    readonly property int tagSize: Math.max(34, Math.min(104, width * 0.11))
    readonly property bool shown: Window.window ? Window.window.visible : false

    implicitHeight: column.implicitHeight + 144
    radius: 20
    clip: true
    gradient: Gradient {
        GradientStop {
            position: 0
            color: "#07060d"
        }
        GradientStop {
            position: 0.4
            color: "#2a1650"
        }
        GradientStop {
            position: 1
            color: "#07060d"
        }
    }

    TextMetrics {
        id: metrics
        text: card.tag
        font.family: Theme.display
        font.weight: Font.ExtraBold
        font.italic: true
        font.pixelSize: card.tagSize
        font.letterSpacing: card.tagSize * 0.08
    }

    ColumnLayout {
        id: column
        anchors.centerIn: parent
        width: parent.width - 32
        spacing: 14

        AppText {
            text: "CREATED BY"
            font.pixelSize: 12
            font.letterSpacing: 7
            opacity: 0.6
            Layout.alignment: Qt.AlignHCenter
        }

        Item {
            id: word
            implicitWidth: metrics.advanceWidth + 8
            implicitHeight: card.tagSize * 1.4
            Layout.alignment: Qt.AlignHCenter
            Accessible.name: card.tag

            Shape {
                anchors.fill: parent
                layer.enabled: true
                layer.smooth: true

                ShapePath {
                    strokeColor: "transparent"
                    fillGradient: LinearGradient {
                        id: flow
                        property real shift: 0
                        x1: shift
                        x2: shift + word.width * 2
                        y1: 0
                        y2: 0
                        spread: ShapeGradient.RepeatSpread
                        GradientStop {
                            position: 0
                            color: "#ff2d75"
                        }
                        GradientStop {
                            position: 0.33
                            color: "#b26bff"
                        }
                        GradientStop {
                            position: 0.66
                            color: "#22e6ff"
                        }
                        GradientStop {
                            position: 1
                            color: "#ff2d75"
                        }
                    }
                    PathText {
                        x: 0
                        y: 0
                        text: card.tag
                        font: metrics.font
                    }
                }

                NumberAnimation {
                    target: flow
                    property: "shift"
                    from: 0
                    to: word.width * 2
                    duration: 5000
                    loops: Animation.Infinite
                    running: card.shown
                }
            }
            GlitchSlice {
                text: card.tag
                face: metrics.font
                tint: "#ff2d75"
                running: card.shown
                width: word.width
                height: word.height * 0.45
            }
            GlitchSlice {
                text: card.tag
                face: metrics.font
                tint: "#22e6ff"
                running: card.shown
                y: word.height * 0.55
                width: word.width
                height: word.height * 0.45
                delay: 120
            }
        }

        AppText {
            text: "PLAKSH SHARMA"
            font.family: Theme.display
            font.weight: Font.Light
            font.pixelSize: Math.max(16, Math.min(28, card.width * 0.03))
            font.letterSpacing: font.pixelSize * 0.5
            horizontalAlignment: Text.AlignHCenter
            wrapMode: Text.Wrap
            style: Text.Outline
            styleColor: Theme.tint(Theme.accent, 0.35)
            Layout.fillWidth: true
        }
    }
}
