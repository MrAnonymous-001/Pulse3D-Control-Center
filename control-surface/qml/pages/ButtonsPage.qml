import QtQuick
import QtQuick.Layouts
import ".."
import "../components"

ColumnLayout {
    id: page

    readonly property var settings: Store.settings
    readonly property var press: Store.snapshot.lastPress
    readonly property int pressCount: press ? press.count : 0
    readonly property bool needsMixer: !settings.mixerOn && (settings.buttonChat.kind === "balance" || settings.buttonGame.kind === "balance")
    property string lit: ""

    // Light the card for a press that has just happened.
    function flash() {
        if (!press || Date.now() / 1000 - press.at > 3)
            return;
        lit = press.button;
        fade.restart();
    }

    onPressCountChanged: flash()
    Component.onCompleted: flash()

    spacing: 16

    Timer {
        id: fade
        interval: 1500
        onTriggered: page.lit = ""
    }

    Panel {
        visible: page.needsMixer
        Warn {
            text: "Balance changes are only heard when the software mixer is on."
        }
        AppButton {
            text: "Turn mixer on"
            onClicked: Store.setPrefs({ mixerOn: true })
        }
    }

    Columns {
        ButtonCard {
            chat: true
            value: page.settings.buttonChat
            pressed: page.lit === "chat"
            onEdited: action => Store.setButtons({ chat: action })
        }
        ButtonCard {
            value: page.settings.buttonGame
            pressed: page.lit === "game"
            onEdited: action => Store.setButtons({ game: action })
        }
    }

    Panel {
        title: "Check detection"
        hint: page.press ? "Last press: " + page.press.button.toUpperCase() : "No press seen yet"

        Hint {
            text: "Press CHAT on the headset. Its card should light up. If GAME lights up instead, turn this on."
        }
        Toggle {
            label: "Swap CHAT and GAME"
            checked: page.settings.swapButtons
            onToggled: v => Store.setButtons({ swap: v })
        }
        Hint {
            text: "To choose which apps count as game or chat, use the Mixer page. Some games, and apps run as administrator, ignore shortcuts sent this way."
        }
    }
}
