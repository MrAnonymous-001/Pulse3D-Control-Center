import QtQuick
import QtQuick.Layouts
import ".."
import "../components"

ColumnLayout {
    id: page

    readonly property var routing: Store.settings.routing

    // "Not selected", then a missing saved device if there is one, then what's connected.
    function options(names, current, empty) {
        const list = [{ value: null, text: empty || "Not selected" }];
        if (current && names.indexOf(current) < 0)
            list.push({ value: current, text: current + " (not connected)" });
        return list.concat(names.map(n => ({ value: n, text: n })));
    }

    spacing: 16
    Component.onCompleted: Store.scanDevices()

    Panel {
        title: "How audio gets processed"

        Hint {
            text: Store.windows
                ? "Windows only lets an app change other programs' sound if it passes through a virtual device. Install the free VB-CABLE, then choose CABLE Input as the source below. The app makes it your default output while the equaliser runs, and switches back afterwards."
                : "Other programs' sound can only be changed if it passes through a virtual device. Create a null sink, play your programs into it, and choose it as the source below."
        }
        RowLayout {
            spacing: 10
            AppButton {
                text: "Get VB-CABLE"
                ghost: true
                visible: Store.windows
                onClicked: Store.run("open_link", { which: "cable" })
            }
            AppButton {
                text: "Windows sound settings"
                ghost: true
                visible: Store.windows
                onClicked: Store.run("open_link", { which: "sound" })
            }
            AppButton {
                text: "Rescan devices"
                ghost: true
                onClicked: Store.scanDevices()
            }
        }
    }

    Columns {
        Panel {
            title: "Playback"

            SelectBox {
                label: "Source (virtual cable)"
                current: page.routing.source
                options: page.options(Store.devices.outputs, page.routing.source)
                onPicked: v => Store.patchRouting({ source: v })
            }
            SelectBox {
                label: "Headset output"
                current: page.routing.output
                options: page.options(Store.devices.outputs, page.routing.output)
                onPicked: v => Store.patchRouting({ output: v })
            }
            RowLayout {
                spacing: 10
                AppButton {
                    text: "Test left"
                    ghost: true
                    onClicked: Store.run("test_tone", { channel: 0 })
                }
                AppButton {
                    text: "Test right"
                    ghost: true
                    onClicked: Store.run("test_tone", { channel: 1 })
                }
            }
        }
        Panel {
            title: "Microphone"

            SelectBox {
                label: "Headset microphone"
                current: page.routing.mic
                options: page.options(Store.devices.inputs, page.routing.mic)
                onPicked: v => Store.patchRouting({ mic: v })
            }
            SelectBox {
                label: "Send processed voice to (second cable)"
                current: page.routing.micOutput
                options: page.options(Store.devices.outputs, page.routing.micOutput, "Nowhere (monitor only)")
                onPicked: v => Store.patchRouting({ micOutput: v })
            }
            Hint {
                text: "Then select that cable's output as the microphone in your chat app. A second cable is needed, for example VB-Audio's A+B pack."
            }
        }
    }
}
