import QtQuick
import QtQuick.Layouts

RowLayout {
    id: root

    property alias placeholder: field.placeholderText

    signal added(string name)

    function submit() {
        if (field.text.trim() === "")
            return;
        added(field.text);
        field.clear();
    }

    spacing: 10
    Layout.fillWidth: true

    TextBox {
        id: field
        onAccepted: root.submit()
    }
    AppButton {
        text: "Save"
        enabled: field.text.trim() !== ""
        onClicked: root.submit()
    }
}
