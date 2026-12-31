import QtQuick
import QtQuick.Controls.Basic
import QtQuick.Layouts
import ".."

ColumnLayout {
    id: root

    property string label
    // [{ value, text }]
    property var options: []
    property var current

    signal picked(var value)

    // Compared as text, so an unchanged list never resets an open popup.
    readonly property string optionsKey: JSON.stringify(options)

    function sync() {
        box.currentIndex = box.model.findIndex(o => o.value === current);
    }

    onCurrentChanged: sync()

    spacing: 6
    Layout.fillWidth: true

    Strong {
        text: root.label
        wrapMode: Text.Wrap
        Layout.fillWidth: true
    }

    ComboBox {
        id: box
        model: JSON.parse(root.optionsKey)
        textRole: "text"
        Layout.fillWidth: true
        Accessible.name: root.label
        onModelChanged: root.sync()
        onActivated: index => root.picked(model[index].value)
        Component.onCompleted: root.sync()

        contentItem: AppText {
            leftPadding: 12
            rightPadding: 28
            text: box.displayText
            verticalAlignment: Text.AlignVCenter
            elide: Text.ElideRight
        }

        indicator: AppText {
            x: box.width - width - 12
            anchors.verticalCenter: parent.verticalCenter
            text: "▾"
            color: Theme.muted
        }

        background: Rectangle {
            implicitHeight: 38
            radius: 10
            color: Theme.field
            border.color: box.visualFocus ? Theme.accent : Theme.line
        }

        delegate: ItemDelegate {
            id: item
            required property var modelData
            required property int index

            width: box.width - 2
            highlighted: box.highlightedIndex === index

            contentItem: AppText {
                text: item.modelData.text
                elide: Text.ElideRight
            }
            background: Rectangle {
                color: item.highlighted ? Theme.tint(Theme.accent, 0.35) : "transparent"
            }
        }

        popup: Popup {
            y: box.height + 4
            width: box.width
            implicitHeight: Math.min(contentItem.implicitHeight + 2, 320)
            padding: 1

            contentItem: ListView {
                clip: true
                implicitHeight: contentHeight
                model: box.popup.visible ? box.delegateModel : null
                currentIndex: box.highlightedIndex
                ScrollIndicator.vertical: ScrollIndicator {}
            }
            background: Rectangle {
                radius: 10
                color: Theme.field
                border.color: Theme.line
            }
        }
    }
}
