import QtQuick

Item {
    width: 400
    height: 300

    component Block: Rectangle { width: 100; height: 20; color: "steelblue" }
    component Figure: Item {
        property alias text: cell.text
        property alias inset: cell.anchors.rightMargin
        width: 200; height: 24
        Text { text: "Item"; font.pixelSize: 16 }
        Text { id: cell; anchors.right: parent.right; font.pixelSize: 16 }
    }

    Item {
        id: stray
        anchors.fill: parent
        Block {}
        Block { y: 30 }
        Block { objectName: "stray"; x: 7; y: 60 }
        Block { y: 90 }
        Block { y: 120 }
    }
    Item {
        id: straight
        anchors.fill: parent
        Rectangle { anchors.fill: parent; color: "gainsboro" }
        Block {}
        Block { y: 30 }
        Block { y: 60 }
        Block { x: 24; y: 90 }
        Block { y: 120; width: 380; anchors.horizontalCenter: parent.horizontalCenter }
    }
    Item {
        id: numbers
        anchors.fill: parent
        Column {
            Figure { text: "1,204" }
            Figure { text: "86" }
            Figure { objectName: "off"; text: "940"; inset: 12 }
            Figure { text: "12" }
        }
    }

    FaultCase {
        name: "alignment"
        function test_block_off_its_peers() {
            const found = check(stray, [], ["alignment stray"]);
            compare(found.report.alignment[0].detail, "left edge 7 px off its 4 peers");
        }
        function test_blocks_in_line() { check(straight); }
        function test_number_off_its_column() { check(numbers, [], ["alignment off > Text[1]"]); }
    }
}
