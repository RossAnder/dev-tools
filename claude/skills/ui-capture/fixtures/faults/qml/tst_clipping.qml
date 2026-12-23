import QtQuick

Item {
    width: 400
    height: 300

    component Row20: Text { height: 20; font.pixelSize: 16; text: "Row" }

    Item {
        id: cut
        anchors.fill: parent
        Rectangle {
            objectName: "card"
            width: 200; height: 50; clip: true; color: "gainsboro"
            Column {
                Row20 {}
                Row20 {}
                Row20 { objectName: "third" }
                Row20 {}
            }
        }
        Rectangle {
            y: 100; width: 200; height: 50; clip: true; color: "gainsboro"
            Rectangle { objectName: "filledRow"; y: 30; width: 200; height: 30; color: "khaki"; Row20 {} }
        }
    }
    Item {
        id: whole
        anchors.fill: parent
        Rectangle {
            width: 200; height: 60; clip: true; color: "gainsboro"
            Column { Row20 {} Row20 {} Row20 {} }
        }
    }
    Item {
        id: scrolled
        anchors.fill: parent
        Flickable {
            width: 200; height: 50; clip: true
            contentHeight: rows.height
            contentY: 10
            Column { id: rows; Repeater { model: 10; Row20 {} } }
        }
        ListView {
            id: list
            x: 200; width: 200; height: 50; clip: true
            model: 10
            headerPositioning: ListView.OverlayHeader
            header: Rectangle { z: 2; width: 200; height: 20; color: "khaki"; Row20 { text: "Name" } }
            delegate: Row20 { required property int index }
        }
    }
    Item {
        id: wheel
        anchors.fill: parent
        PathView {
            width: 100; height: 50; clip: true
            model: 5
            path: Path { startX: 50; startY: -20; PathLine { x: 50; y: 80 } }
            delegate: Row20 { required property int index }
        }
    }
    Item {
        id: unreachable
        anchors.fill: parent
        Flickable {
            width: 200; height: 50; clip: true
            contentHeight: 50
            Column { Row20 {} Row20 {} Row20 { objectName: "stuck" } }
        }
    }
    Item {
        id: outside
        anchors.fill: parent
        Row20 { objectName: "partly"; x: 380; text: "Partly out" }
        Row20 { objectName: "wholly"; y: 320 }
        Rectangle { objectName: "panel"; x: -30; y: 100; width: 100; height: 60; color: "khaki"; Row20 { x: 5 } }
    }
    Item {
        id: inside
        anchors.fill: parent
        Rectangle { anchors.fill: parent; anchors.margins: -4; color: "gainsboro" }
        Row20 { anchors.right: parent.right; anchors.bottom: parent.bottom }
        Row20 { y: 320; visible: false }
        Row20 { y: 320; opacity: 0 }
    }

    FaultCase {
        name: "clipping"
        function test_row_cut_by_a_card() { check(cut, ["clipping filledRow", "clipping third"]); }
        function test_rows_that_fit_a_card() { check(whole); }
        function test_row_half_scrolled() {
            list.contentY = 13;
            const found = check(scrolled);
            compare(found.report.content, [400, 300 + 170]);
        }
        function test_row_half_turned_in() { check(wheel); }
        function test_row_no_scrolling_reaches() { check(unreachable, ["clipping stuck"]); }
        function test_items_out_of_the_window() {
            check(outside, ["offscreen panel", "offscreen partly", "offscreen wholly"]);
        }
        function test_items_in_the_window() { check(inside); }
    }
}
