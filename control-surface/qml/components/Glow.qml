import QtQuick
import QtQuick.Shapes
import ".."

// The soft accent light behind the window.
Shape {
    id: glow
    property real strength: 0.26

    ShapePath {
        strokeColor: "transparent"
        fillGradient: RadialGradient {
            centerX: glow.width / 2
            centerY: glow.height / 2
            focalX: centerX
            focalY: centerY
            centerRadius: glow.width / 2
            GradientStop {
                position: 0
                color: Theme.tint(Theme.accent, glow.strength)
            }
            GradientStop {
                position: 1
                color: Theme.tint(Theme.accent, 0)
            }
        }
        PathAngleArc {
            centerX: glow.width / 2
            centerY: glow.height / 2
            radiusX: glow.width / 2
            radiusY: glow.height / 2
            sweepAngle: 360
        }
    }
}
