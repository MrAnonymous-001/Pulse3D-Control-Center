import QtQuick
import QtQuick.Controls.Basic
import QtQuick.Layouts
import com.pulse3d.backend
import "components"

ApplicationWindow {
    id: window

    readonly property bool compact: width < 940
    property int page: 0
    readonly property var pages: [
        { name: "Home", icon: "M3 11 l9 -8 9 8 v9 a1 1 0 0 1 -1 1 h-5 v-6 H9 v6 H4 a1 1 0 0 1 -1 -1 z" },
        { name: "Equalizer", icon: "M5 3 v7 M5 14 v7 M12 3 v3 M12 10 v11 M19 3 v11 M19 18 v3 M2 14 h6 M9 6 h6 M16 18 h6" },
        { name: "Mixer", icon: "M3 8 h13 l-3 -3 M21 16 H8 l3 3" },
        { name: "Buttons", icon: "M8 6 h8 a6 6 0 0 1 0 12 H8 A6 6 0 0 1 8 6 z M8 10 v4 M6 12 h4 M15 11 h0.01 M17 13 h0.01" },
        { name: "Microphone", icon: "M12 3 a3 3 0 0 1 3 3 v6 a3 3 0 0 1 -6 0 V6 a3 3 0 0 1 3 -3 z M5 11 a7 7 0 0 0 14 0 M12 18 v3" },
        { name: "Profiles", icon: "M4 5 h16 M4 12 h16 M4 19 h10" },
        { name: "Setup", icon: "M9 2 v6 M15 2 v6 M6 8 h12 v3 a6 6 0 0 1 -12 0 z M12 17 v5" },
        { name: "Device", icon: "M3 12 h4 l3 8 4 -16 3 8 h4" },
        { name: "Settings", icon: "M12 8 a4 4 0 1 0 0 8 a4 4 0 1 0 0 -8 z M12 2 v3 M12 19 v3 M2 12 h3 M19 12 h3 M5 5 l2 2 M17 17 l2 2 M5 19 l2 -2 M17 7 l2 -2" },
        { name: "Creator", icon: "M3 7 l4 4 5 -7 5 7 4 -4 -2 12 H5 z" }
    ]
    readonly property string problem: Store.error || (Store.snapshot ? Store.snapshot.notice || "" : "")

    function bringForward() {
        if (visibility === Window.Minimized)
            showNormal();
        else
            show();
        raise();
        requestActivate();
    }

    width: 1180
    height: 780
    minimumWidth: 720
    minimumHeight: 560
    title: "PULSE 3D Control Center"
    color: Theme.background
    visible: false

    Component.onCompleted: {
        if (Qt.application.arguments.indexOf("--hidden") < 0)
            bringForward();
    }

    onClosing: close => {
        if (!Store.settings.closeToTray) {
            Qt.quit();
            return;
        }
        // Without a tray there would be no way back to a hidden window.
        close.accepted = false;
        if (tray.available)
            hide();
        else
            showMinimized();
    }

    Connections {
        target: Backend

        function onBanner(title, detail) {
            overlay.flash(title, detail);
        }
        function onNotification(body) {
            if (tray.available && tray.supportsMessages)
                tray.showMessage("PULSE 3D", body);
            else
                overlay.flash("PULSE 3D", body);
        }
        function onShowRequested() {
            window.bringForward();
            Store.refresh();
        }
    }

    // Live meters, only while something on screen uses them.
    Timer {
        interval: 50
        repeat: true
        running: window.visible && window.visibility !== Window.Minimized && ["Home", "Equalizer", "Microphone", "Device"].indexOf(window.pages[window.page].name) >= 0
        onTriggered: Backend.pollMeters()
    }
    // Keeps "x min ago" honest.
    Timer {
        interval: 30000
        repeat: true
        running: window.visible
        onTriggered: Store.refresh()
    }

    Tray {
        id: tray
        onShowRequested: window.bringForward()
    }
    BannerWindow {
        id: overlay
        transientParent: null
    }
    Smoke {
        window: window
        overlay: overlay
        surface: surface
    }

    Rectangle {
        id: surface
        anchors.fill: parent
        color: Theme.background
        clip: true

        Glow {
            width: parent.width * 0.6
            height: width
            x: parent.width - width * 0.83
            y: -width / 2
        }
        Glow {
            width: parent.width * 0.6
            height: width
            x: -width / 5
            y: parent.height - width * 0.37
            opacity: 0.55
        }

        Rectangle {
            id: sidebar
            width: window.compact ? 62 : 208
            height: parent.height
            color: "#8c0a0b14"

            Rectangle {
                anchors.right: parent.right
                width: 1
                height: parent.height
                color: Theme.line
            }

            ColumnLayout {
                anchors {
                    fill: parent
                    topMargin: window.compact ? 14 : 18
                    bottomMargin: 14
                    leftMargin: window.compact ? 8 : 12
                    rightMargin: window.compact ? 8 : 12
                }
                spacing: 3

                RowLayout {
                    visible: !window.compact
                    spacing: 10
                    Layout.leftMargin: 8
                    Layout.bottomMargin: 15

                    Rectangle {
                        implicitWidth: 10
                        implicitHeight: 30
                        radius: 5
                        color: Theme.accent
                    }
                    Column {
                        AppText {
                            text: "PULSE 3D"
                            font.family: Theme.display
                            font.weight: Font.DemiBold
                        }
                        AppText {
                            text: "Control Center"
                            font.pixelSize: 11
                            color: Theme.muted
                        }
                    }
                }

                Repeater {
                    model: window.pages.length

                    NavButton {
                        required property int index
                        text: window.pages[index].name
                        iconPath: window.pages[index].icon
                        compact: window.compact
                        on: window.page === index
                        onClicked: window.page = index
                    }
                }

                Item {
                    Layout.fillHeight: true
                }

                Rectangle {
                    id: pill
                    readonly property var headset: Store.snapshot.headset
                    readonly property var live: Store.snapshot.device.live

                    Layout.fillWidth: true
                    implicitHeight: 56
                    radius: 13
                    color: Theme.glass
                    border.color: Theme.line

                    Rectangle {
                        id: dot
                        x: window.compact ? (parent.width - width) / 2 : 12
                        anchors.verticalCenter: parent.verticalCenter
                        width: 8
                        height: 8
                        radius: 4
                        color: pill.live && pill.live.status.headsetOn ? Theme.good : "#5b5f78"
                    }
                    Column {
                        visible: !window.compact
                        anchors {
                            left: dot.right
                            leftMargin: 10
                            right: parent.right
                            rightMargin: 8
                            verticalCenter: parent.verticalCenter
                        }
                        Strong {
                            width: parent.width
                            font.pixelSize: 12
                            text: pill.headset.title
                            elide: Text.ElideRight
                        }
                        AppText {
                            width: parent.width
                            font.pixelSize: 11
                            color: Theme.muted
                            elide: Text.ElideRight
                            text: pill.headset.battery !== "—" ? "Battery " + pill.headset.battery : pill.headset.batteryNote
                        }
                    }
                }
            }
        }

        Flickable {
            id: scroller
            anchors {
                left: sidebar.right
                right: parent.right
                top: parent.top
                bottom: parent.bottom
            }
            clip: true
            contentWidth: width
            contentHeight: column.implicitHeight + 62
            boundsBehavior: Flickable.StopAtBounds
            ScrollBar.vertical: ScrollBar {}

            ColumnLayout {
                id: column
                x: (parent.width - width) / 2
                y: 22
                width: Math.min(scroller.width - 48, 1120)
                spacing: 16

                Warn {
                    visible: window.problem !== ""
                    text: window.problem
                    trailing: Store.error !== "" ? 70 : 0

                    LinkText {
                        anchors {
                            right: parent.right
                            rightMargin: 12
                            verticalCenter: parent.verticalCenter
                        }
                        visible: Store.error !== ""
                        text: "Dismiss"
                        onClicked: Store.error = ""
                    }
                }
                AppText {
                    visible: window.page !== 0
                    text: window.pages[window.page].name
                    font.family: Theme.display
                    font.weight: Font.DemiBold
                    font.pixelSize: 24
                }
                Loader {
                    id: loader
                    source: "pages/" + window.pages[window.page].name + "Page.qml"
                    Layout.fillWidth: true
                    onLoaded: {
                        scroller.contentY = 0;
                        enter.restart();
                    }

                    transform: Translate {
                        id: slide
                    }
                    ParallelAnimation {
                        id: enter
                        NumberAnimation {
                            target: loader
                            property: "opacity"
                            from: 0
                            to: 1
                            duration: 320
                            easing.type: Easing.OutCubic
                        }
                        NumberAnimation {
                            target: slide
                            property: "y"
                            from: 10
                            to: 0
                            duration: 320
                            easing.type: Easing.OutCubic
                        }
                    }
                }
            }
        }
    }
}
