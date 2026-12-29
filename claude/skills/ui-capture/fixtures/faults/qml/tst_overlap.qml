import QtQuick

Item {
    width: 400
    height: 300

    component Label: Text { font.pixelSize: 16; text: "A label of words" }
    component Picture: Image {
        width: 200; height: 60
        source: "data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mNk+M9QDwADhgGAWjR9awAAAABJRU5ErkJggg=="
    }
    component Fade: Rectangle {
        width: 200; height: 14
        gradient: Gradient {
            GradientStop { position: 0; color: "transparent" }
            GradientStop { position: 1; color: "white" }
        }
    }

    Item {
        id: crossing
        anchors.fill: parent
        Label { objectName: "one" }
        Label { objectName: "two"; x: 40; y: 4 }
    }
    Item {
        id: apart
        anchors.fill: parent
        Label {}
        Label { y: 24 }
        Label { x: 200 }
    }
    Item {
        id: swatch
        anchors.fill: parent
        Label { objectName: "named" }
        Rectangle { objectName: "swatch"; x: 20; y: 4; width: 12; height: 12; color: "crimson" }
        Rectangle { y: 40; width: 200; height: 30; color: "khaki" }
        Label { x: 10; y: 45 }
    }
    Item {
        id: marked
        anchors.fill: parent
        Label {}
        Fade { property bool captureOverlay: true; y: 6 }
        Item {
            property bool captureOverlay: true
            Label { x: 30; y: 3 }
        }
    }
    Item {
        id: unmarked
        anchors.fill: parent
        Label { objectName: "faded" }
        Fade { objectName: "fade"; y: 10 }
    }
    Item {
        id: panel
        anchors.fill: parent
        Label { objectName: "under" }
        Rectangle { objectName: "menu"; x: 20; width: 200; height: 60; color: "khaki"; Label { y: 4 } }
    }
    Item {
        id: pictureOver
        anchors.fill: parent
        Label { objectName: "hidden"; x: 20; y: 20 }
        Picture { objectName: "picture" }
    }
    Item {
        id: pictureBehind
        anchors.fill: parent
        Picture { objectName: "ground" }
        Label { x: 20; y: 20 }
    }
    Item {
        id: bar
        anchors.fill: parent
        Flickable {
            anchors.fill: parent
            contentHeight: rows.height + 40
            Column { id: rows; Repeater { model: 30; Label { height: 20 } } }
        }
        Rectangle { y: 265; width: 400; height: 35; color: "khaki"; Label { y: 10 } }
    }
    Item {
        id: lastRow
        anchors.fill: parent
        Flickable {
            id: full
            anchors.fill: parent
            contentHeight: 600
            Label { objectName: "last"; y: 580 }
        }
        Rectangle { objectName: "bar"; y: 265; width: 400; height: 35; color: "khaki"; Label { y: 10 } }
    }

    FaultCase {
        name: "overlap"
        function test_labels_crossing() { check(crossing, ["overlap one | two"]); }
        function test_labels_apart() { check(apart); }
        function test_swatch_over_text() { check(swatch, ["overlap named | swatch"]); }
        function test_marked_fade() { check(marked); }
        function test_unmarked_fade() { check(unmarked, ["overlap faded | fade"]); }
        function test_panel_over_text() { check(panel, [], ["covered menu"]); }
        function test_picture_over_text() { check(pictureOver, ["overlap hidden | picture"]); }
        function test_picture_behind_text() {
            compare(pictureBehind.children[0].status, Image.Ready);
            check(pictureBehind);
        }
        function test_bar_over_scrolling_rows() { check(bar); }
        function test_bar_over_the_last_row() {
            full.contentY = 300;
            check(lastRow, [], ["covered bar"]);
        }
    }
}
