import QtQuick
import QtQuick.Dialogs
import QtQuick.Layouts
import com.pulse3d.backend
import ".."

// What one of the headset's CHAT / GAME buttons does.
Panel {
    id: card

    property bool chat: false
    property var value: ({ kind: "nothing" })
    property bool pressed: false
    // The choice on screen; keys and files are only saved once complete.
    property string kind: value.kind

    readonly property string buttonName: chat ? "CHAT button" : "GAME button"
    readonly property var presetNames: Store.settings.presets.map(p => p.name)
    readonly property var actions: [
        { value: "balance", text: "Move game / chat balance" },
        { value: "nothing", text: "Do nothing" },
        { value: "nextPreset", text: "Next preset" },
        { value: "prevPreset", text: "Previous preset" },
        { value: "preset", text: "Switch to a preset" },
        { value: "bypass", text: "Bypass effects on / off" },
        { value: "micMute", text: "Mute processed mic on / off" },
        { value: "playPause", text: "Play / pause media" },
        { value: "nextTrack", text: "Next track" },
        { value: "prevTrack", text: "Previous track" },
        { value: "keys", text: "Press a keyboard shortcut" },
        { value: "run", text: "Open a file or program" },
        { value: "volumeMute", text: "Mute PC volume" },
        { value: "screenshot", text: "Screenshot (snip)" },
        { value: "showApp", text: "Open Control Center" },
        { value: "batteryStatus", text: "Show battery level" }
    ]

    signal edited(var action)

    function choose(next) {
        kind = next;
        if (next === "preset")
            edited({ kind: next, name: presetNames[0] });
        else if (next !== "keys" && next !== "run")
            edited({ kind: next });
    }

    // Strings only signal when they really change, so a refresh keeps an unsaved draft.
    readonly property string savedKind: value.kind
    readonly property string savedKeys: value.keys || ""
    onSavedKindChanged: kind = savedKind
    onSavedKeysChanged: {
        if (savedKeys)
            keys.text = savedKeys;
    }
    Component.onCompleted: keys.text = savedKeys

    title: buttonName
    hint: pressed ? "Pressed just now" : ""
    lit: pressed

    SelectBox {
        label: card.buttonName + " does"
        options: card.actions
        current: card.kind
        onPicked: next => card.choose(next)
    }
    SelectBox {
        visible: card.kind === "preset"
        label: "Preset"
        options: card.presetNames.map(name => ({ value: name, text: name }))
        current: card.value.name
        onPicked: name => card.edited({ kind: "preset", name: name })
    }
    RowLayout {
        visible: card.kind === "run"
        spacing: 10
        Layout.fillWidth: true

        AppButton {
            text: "Choose file…"
            onClicked: picker.open()
        }
        Hint {
            text: card.value.path || "No file chosen"
            elide: Text.ElideMiddle
            wrapMode: Text.NoWrap
        }
    }
    AppButton {
        text: "Test"
        enabled: card.kind === card.value.kind
        onClicked: Store.run("test_button", { chat: card.chat })
    }
    RowLayout {
        visible: card.kind === "keys"
        spacing: 10
        Layout.fillWidth: true

        TextBox {
            id: keys
            placeholderText: "Ctrl+Shift+M"
            Accessible.name: card.buttonName + " shortcut"
            onAccepted: save.clicked()
        }
        AppButton {
            id: save
            text: "Save"
            enabled: keys.text.trim() !== ""
            onClicked: card.edited({ kind: "keys", keys: keys.text })
        }
        Hint {
            text: card.value.kind === "keys" && card.value.keys === keys.text ? "Saved" : "Not saved yet"
            Layout.fillWidth: false
        }
    }

    FileDialog {
        id: picker
        onAccepted: card.edited({ kind: "run", path: Backend.localPath(selectedFile) })
    }
}
