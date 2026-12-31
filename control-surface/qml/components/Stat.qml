import QtQuick
import QtQuick.Layouts
import ".."

ColumnLayout {
    id: stat
    property string label
    property string value
    property string note

    spacing: 2
    Layout.fillWidth: true
    Layout.preferredWidth: 1
    Layout.alignment: Qt.AlignTop

    Hint {
        text: stat.label
    }
    AppText {
        text: stat.value
        font.family: Theme.display
        font.weight: Font.DemiBold
        font.pixelSize: 27
    }
    Hint {
        text: stat.note
        font.pixelSize: 11
    }
}
