import QtQuick
import QtQuick.Shapes

// A 24x24 line icon drawn at 18x18.
Item {
    id: icon
    property string path
    property color color

    implicitWidth: 18
    implicitHeight: 18

    Shape {
        width: 24
        height: 24
        scale: 0.75
        transformOrigin: Item.TopLeft
        layer.enabled: true
        layer.smooth: true
        layer.textureSize: Qt.size(72, 72)

        ShapePath {
            strokeColor: icon.color
            strokeWidth: 1.7
            fillColor: "transparent"
            capStyle: ShapePath.RoundCap
            joinStyle: ShapePath.RoundJoin
            PathSvg {
                path: icon.path
            }
        }
    }
}
