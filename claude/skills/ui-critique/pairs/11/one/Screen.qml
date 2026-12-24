import QtQuick

Rectangle {
    id: screen

    readonly property color ink: "#f1e9e0"
    readonly property color dim: "#a3968b"
    readonly property color ember: "#ee6c3a"

    width: 640
    height: 440
    color: "#211b18"

    component Label: Text {
        font.family: "Liberation Sans"
        font.pixelSize: 16
        color: screen.ink
    }

    component ReadingTile: Rectangle {
        id: tile
        property string name
        property string reading
        property string more
        property color mark: screen.ink

        width: 280
        height: 122
        radius: 10
        color: "#2e2622"

        Label { x: 20; y: 16; text: tile.name; color: screen.dim }
        Label { x: 20; y: 36; text: tile.reading; color: tile.mark; font.pixelSize: 42 }
        Label { x: 20; y: 88; text: tile.more; color: screen.dim; font.pixelSize: 15 }
    }

    Label { x: 32; y: 24; text: "Batch 14, Huehue"; font.pixelSize: 22 }
    Label { x: 408; width: 200; y: 29; horizontalAlignment: Text.AlignRight; text: "Browning"; color: screen.dim }

    Grid {
        x: 32
        y: 70
        columns: 2
        spacing: 16
        ReadingTile { name: "Time"; reading: "7:42"; more: "Started at 14:06" }
        ReadingTile { name: "Beans"; reading: "178°"; more: "Rising 9° a minute"; mark: screen.ember }
        ReadingTile { name: "First crack"; reading: "9:40"; more: "At about 196°" }
        ReadingTile { name: "Tip out"; reading: "11:20"; more: "At about 211°" }
    }

    Rectangle {
        x: 32
        y: 362
        width: 576
        height: 10
        radius: 5
        color: "#3b312c"
        Rectangle { width: 391; height: 10; radius: 5; color: screen.ink }
    }
    Label { x: 32; y: 384; text: "68% done"; color: screen.dim }
    Label { x: 408; width: 200; y: 384; horizontalAlignment: Text.AlignRight; text: "3:38 left"; color: screen.dim }
}
