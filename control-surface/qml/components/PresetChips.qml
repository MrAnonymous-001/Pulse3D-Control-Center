import QtQuick
import QtQuick.Layouts
import ".."

Flow {
    spacing: 8
    Layout.fillWidth: true

    // A count as the model keeps the chips alive across snapshots.
    Repeater {
        model: Store.settings.presets.length

        Chip {
            readonly property var preset: Store.settings.presets[index] || ({ name: "" })
            text: preset.name
            on: preset.name === Store.settings.preset
            onClicked: Store.act({ type: "preset", name: preset.name })
        }
    }
}
