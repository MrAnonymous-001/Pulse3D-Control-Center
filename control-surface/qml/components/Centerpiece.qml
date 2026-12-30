import QtQuick
import QtQuick.Shapes
import QtQuick.Window
import com.pulse3d.backend
import ".."

// Original headphone artwork; the rings breathe with the real output level.
Item {
    id: centre
    property bool active: false
    property real level: 0
    readonly property bool shown: Window.window ? Window.window.visible : false

    implicitWidth: 250
    implicitHeight: 250

    Connections {
        target: Backend

        function onMeters(spectrum, output, mic, buffered, underruns) {
            centre.level = Math.max(output, centre.level * 0.86);
        }
    }

    Repeater {
        model: [
            { inset: 30, opacity: 0.35, swell: 0.07 },
            { inset: 14, opacity: 0.18, swell: 0.12 },
            { inset: 0, opacity: 0.08, swell: 0.18 }
        ]

        Rectangle {
            required property var modelData

            anchors.centerIn: parent
            width: 250 - modelData.inset * 2
            height: width
            radius: width / 2
            color: "transparent"
            border.color: Theme.accent
            opacity: modelData.opacity
            scale: 1 + centre.level * modelData.swell
            antialiasing: true
        }
    }

    // Drawn on a 240x240 grid and shown at 220.
    Item {
        id: art
        property real lift: 0

        width: 240
        height: 240
        x: 5
        y: 5 + lift
        scale: 220 / 240

        SequentialAnimation on lift {
            running: centre.shown
            loops: Animation.Infinite
            NumberAnimation {
                to: -7
                duration: 3500
                easing.type: Easing.InOutSine
            }
            NumberAnimation {
                to: 0
                duration: 3500
                easing.type: Easing.InOutSine
            }
        }

        Shape {
            anchors.fill: parent
            layer.enabled: true
            layer.smooth: true
            layer.textureSize: Qt.size(480, 480)

            ShapePath {
                strokeColor: "#c9ccea"
                strokeWidth: 14
                fillColor: "transparent"
                capStyle: ShapePath.RoundCap
                PathSvg {
                    path: "M45 135 C40 66 76 32 120 32 C164 32 200 66 195 135"
                }
            }
            ShapePath {
                strokeColor: "#2a2d45"
                strokeWidth: 9
                fillColor: "transparent"
                capStyle: ShapePath.RoundCap
                PathSvg {
                    path: "M58 128 C56 78 84 52 120 52 C156 52 184 78 182 128"
                }
            }
        }

        Repeater {
            model: [32, 160]

            Rectangle {
                required property int modelData

                x: modelData
                y: 112
                width: 48
                height: 86
                radius: 23
                gradient: Gradient {
                    GradientStop {
                        position: 0
                        color: "#f4f5ff"
                    }
                    GradientStop {
                        position: 1
                        color: "#8f93b8"
                    }
                }

                Rectangle {
                    x: 10
                    y: 14
                    width: 28
                    height: 58
                    radius: 14
                    color: "#171928"
                }
                Rectangle {
                    x: 21
                    y: 26
                    width: 6
                    height: 34
                    radius: 3
                    color: centre.active ? Theme.accent : "#555a78"
                    Behavior on color {
                        ColorAnimation {
                            duration: 400
                        }
                    }
                }
            }
        }
    }
}
