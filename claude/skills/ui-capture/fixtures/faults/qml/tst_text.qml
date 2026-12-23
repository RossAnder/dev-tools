import QtQuick

Item {
    width: 400
    height: 300

    component Label: Text { font.pixelSize: 16 }

    Item {
        id: wide
        anchors.fill: parent
        Label { objectName: "wide"; width: 60; text: "A label far wider than its box" }
        Label { y: 40; width: 300; text: "Fits" }
    }
    Item {
        id: tall
        anchors.fill: parent
        Label { objectName: "tall"; width: 100; height: 20; wrapMode: Text.Wrap; text: "Words that wrap over several lines" }
        Label { y: 150; width: 100; height: 17; text: "Snug" }
    }
    Item {
        id: spilled
        anchors.fill: parent
        Rectangle {
            objectName: "button"
            x: 20; y: 20; width: 60; height: 30; color: "steelblue"
            Label { objectName: "spilled"; x: 8; y: 5; text: "Longer than the button" }
        }
        Item {
            x: 20; y: 80; width: 60; height: 30
            Rectangle { anchors.fill: parent; color: "steelblue" }
            Label { objectName: "past"; x: 8; y: 5; text: "Longer than its ground" }
        }
    }
    Item {
        id: held
        anchors.fill: parent
        Rectangle {
            x: 20; y: 20; width: 200; height: 30; color: "steelblue"; border { width: 1; color: "navy" }
            Label { anchors.centerIn: parent; text: "Held" }
            Rectangle { x: 192; y: -8; width: 16; height: 16; radius: 8; color: "crimson" }
        }
    }
    Item {
        id: elided
        anchors.fill: parent
        Label { objectName: "elided"; width: 60; elide: Text.ElideRight; text: "A label far wider than its box" }
        Label { objectName: "counted"; y: 40; width: 100; wrapMode: Text.Wrap; maximumLineCount: 1; text: "Words that wrap over several lines" }
    }
    Item {
        id: fields
        anchors.fill: parent
        TextInput { width: 60; clip: true; font.pixelSize: 16; text: "a long value that scrolls inside" }
        TextInput { objectName: "bare"; x: 150; y: 40; width: 60; font.pixelSize: 16; text: "a long value that runs out" }
    }

    FaultCase {
        name: "text"
        function test_label_wider_than_its_box() {
            const found = check(wide, ["overflow wide"]);
            verify(/wider than its box 60x/.test(found.geometry[0].detail), found.geometry[0].detail);
        }
        function test_label_taller_than_its_box() { check(tall, ["overflow tall"]); }
        function test_label_past_a_painted_box() { check(spilled, ["overflow past", "overflow spilled"]); }
        function test_label_inside_a_painted_box() { check(held); }
        function test_shortened_label() { check(elided, [], ["truncated counted", "truncated elided"]); }
        function test_field_value() { check(fields, ["overflow bare"]); }
    }
}
