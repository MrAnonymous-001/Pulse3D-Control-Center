import QtQml
import Qt.labs.platform as Platform

Platform.SystemTrayIcon {
    id: tray

    signal showRequested

    readonly property var settings: Store.settings
    readonly property int presetCount: settings ? settings.presets.length : 0

    visible: true
    icon.source: "../assets/icons/icon.png"
    tooltip: "PULSE 3D Control Center"
    onActivated: reason => {
        if (reason === Platform.SystemTrayIcon.Trigger)
            tray.showRequested();
    }

    menu: Platform.Menu {
        id: entries

        Platform.MenuItem {
            text: "Open Control Center"
            onTriggered: tray.showRequested()
        }
        Platform.MenuItem {
            text: tray.settings && tray.settings.params.bypass ? "Turn processing on" : "Bypass processing"
            onTriggered: Store.patchParams({ bypass: !tray.settings.params.bypass })
        }
        Platform.MenuSeparator {}
        // Presets are inserted here.
        Platform.MenuSeparator {}
        Platform.MenuItem {
            text: "Quit"
            onTriggered: Qt.quit()
        }
    }

    property Instantiator presets: Instantiator {
        model: tray.presetCount
        delegate: Platform.MenuItem {
            readonly property var preset: tray.settings.presets[index] || ({ name: "" })
            text: (preset.name === tray.settings.preset ? "• " : "") + preset.name
            onTriggered: Store.act({ type: "preset", name: preset.name })
        }
        onObjectAdded: (index, item) => entries.insertItem(3 + index, item)
        onObjectRemoved: (index, item) => entries.removeItem(item)
    }
}
