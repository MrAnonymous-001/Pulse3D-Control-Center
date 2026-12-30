import QtQuick

// A slice of a word in one colour that jumps sideways now and then.
Item {
    id: slice
    property alias text: copy.text
    property alias face: copy.font
    property alias tint: copy.color
    property bool running: false
    property int delay: 0

    clip: true
    opacity: 0

    Text {
        id: copy
        y: -slice.y
    }

    SequentialAnimation {
        running: slice.running
        loops: Animation.Infinite

        PauseAnimation {
            duration: 2760 + slice.delay
        }
        PropertyAction {
            target: slice
            property: "opacity"
            value: 0.8
        }
        PropertyAction {
            target: slice
            property: "x"
            value: -5
        }
        PauseAnimation {
            duration: 90
        }
        PropertyAction {
            target: slice
            property: "x"
            value: 5
        }
        PauseAnimation {
            duration: 60
        }
        PropertyAction {
            target: slice
            property: "opacity"
            value: 0
        }
        PropertyAction {
            target: slice
            property: "x"
            value: 0
        }
        PauseAnimation {
            duration: 90
        }
    }
}
