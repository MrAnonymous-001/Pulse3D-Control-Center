pragma Singleton
import QtQuick

QtObject {
    readonly property color accent: Store.settings ? Store.settings.accent : "#7c6cff"
    readonly property color text: "#eef0fb"
    readonly property color muted: "#969bb8"
    readonly property color background: "#090a11"
    // #AARRGGBB
    readonly property color glass: "#0bffffff"
    readonly property color line: "#17ffffff"
    readonly property color track: "#2b2e44"
    readonly property color field: "#151726"
    readonly property color well: "#191b2b"
    readonly property color warning: "#ffd28a"
    readonly property color good: "#3ddc97"
    readonly property color bad: "#ff7a7a"

    readonly property string sans: regular.name
    readonly property string display: displaySemiBold.name

    property FontLoader regular: FontLoader {
        source: "../assets/fonts/Manrope-Regular.ttf"
    }
    property FontLoader semiBold: FontLoader {
        source: "../assets/fonts/Manrope-SemiBold.ttf"
    }
    property FontLoader bold: FontLoader {
        source: "../assets/fonts/Manrope-Bold.ttf"
    }
    property FontLoader displayLight: FontLoader {
        source: "../assets/fonts/Sora-Light.ttf"
    }
    property FontLoader displaySemiBold: FontLoader {
        source: "../assets/fonts/Sora-SemiBold.ttf"
    }
    property FontLoader displayExtraBold: FontLoader {
        source: "../assets/fonts/Sora-ExtraBold.ttf"
    }

    function tint(c, alpha) {
        return Qt.rgba(c.r, c.g, c.b, alpha);
    }
}
