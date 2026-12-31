import QtQuick
import QtQuick.Layouts
import QtQuick.Window

// Two columns, or one in a narrow window.
GridLayout {
    readonly property bool narrow: Window.window ? Window.window.compact : false

    columns: narrow ? 1 : 2
    columnSpacing: 16
    rowSpacing: 16
    Layout.fillWidth: true
}
