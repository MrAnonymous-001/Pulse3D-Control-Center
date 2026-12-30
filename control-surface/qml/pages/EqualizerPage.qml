import QtQuick
import QtQuick.Layouts
import ".."
import "../components"

ColumnLayout {
    id: page

    readonly property var params: Store.settings.params
    readonly property var engine: Store.snapshot.engine
    readonly property var bands: ["31", "62", "125", "250", "500", "1k", "2k", "4k", "8k", "16k"]

    function setBand(index, value) {
        Store.patchParams({ eq: params.eq.map((gain, i) => i === index ? value : gain) });
    }

    spacing: 16

    Panel {
        visible: Store.snapshot.apoActive
        Hint {
            text: "Equalizer APO detected. These sliders apply straight to Windows audio. Tick your headset in its Configurator and restart once."
        }
    }

    Panel {
        visible: !Store.snapshot.apoActive && !page.engine.outputRunning

        Warn {
            text: (Store.windows
                ? "The equaliser is off, so these sliders don't change your sound yet. Easiest fix: install the free Equalizer APO, tick your headset, restart, then reopen this app."
                : "The equaliser is off, so these sliders don't change your sound yet. Choose your devices on the Setup page, then turn it on.")
                + (page.engine.outputError ? " (" + page.engine.outputError + ")" : "")
        }
        RowLayout {
            spacing: 10
            AppButton {
                text: "Turn equaliser on"
                onClicked: Store.patchRouting({ engineOn: true })
            }
            AppButton {
                text: "Get Equalizer APO"
                ghost: true
                visible: Store.windows
                onClicked: Store.run("open_link", { which: "apo" })
            }
        }
    }

    Panel {
        title: "10-band equalizer"
        linkText: "Reset bands"
        onLinkClicked: Store.patchParams({ eq: [0, 0, 0, 0, 0, 0, 0, 0, 0, 0] })

        PresetChips {}
        RowLayout {
            spacing: 0
            Layout.fillWidth: true

            Repeater {
                model: 10

                EqBand {
                    required property int index
                    label: page.bands[index]
                    gain: page.params.eq[index]
                    onEdited: value => page.setBand(index, value)
                }
            }
        }
        SpectrumBars {
            implicitHeight: 70
        }
    }

    Columns {
        Panel {
            title: "Tone"

            ValueSlider {
                label: "Bass boost"
                from: 0
                to: 12
                step: 0.5
                value: page.params.bass
                format: Format.dB
                onEdited: v => Store.patchParams({ bass: v })
            }
            ValueSlider {
                label: "Treble"
                from: -12
                to: 12
                step: 0.5
                value: page.params.treble
                format: Format.dB
                onEdited: v => Store.patchParams({ treble: v })
            }
            ValueSlider {
                label: "Clarity"
                from: 0
                to: 1
                step: 0.05
                value: page.params.clarity
                format: Format.pct
                onEdited: v => Store.patchParams({ clarity: v })
            }
            ValueSlider {
                label: "Preamp"
                from: -12
                to: 12
                step: 0.5
                value: page.params.preamp
                format: Format.dB
                onEdited: v => Store.patchParams({ preamp: v })
            }
        }
        Panel {
            title: "Space and safety"

            Toggle {
                label: "Virtual surround"
                note: Store.windows ? "Turn off Windows Spatial Sound while using this" : "Turn off other spatial effects while using this"
                checked: page.params.surround
                onToggled: v => Store.patchParams({ surround: v })
            }
            ValueSlider {
                label: "Surround strength"
                from: 0
                to: 1
                step: 0.05
                value: page.params.surroundAmount
                format: Format.pct
                onEdited: v => Store.patchParams({ surroundAmount: v })
            }
            Hint {
                text: "Real front/back placement needs the cable set to 7.1 and a game that outputs surround. Stereo sources only get a speaker-like widening."
            }
            Toggle {
                label: "Peak limiter"
                note: "Stops boosts from clipping"
                checked: page.params.limiter
                onToggled: v => Store.patchParams({ limiter: v })
            }
        }
    }
}
