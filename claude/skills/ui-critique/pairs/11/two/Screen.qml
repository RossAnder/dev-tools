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

    Label { x: 32; y: 24; text: "7:42"; font.pixelSize: 64 }
    Label { x: 196; y: 24; text: "178°"; font.pixelSize: 64; color: screen.ember }
    Label { x: 32; y: 98; text: "Batch 14, Huehue, since 14:06"; color: screen.dim }
    Label { x: 408; width: 200; y: 34; horizontalAlignment: Text.AlignRight; text: "Tip out at 11:20"; font.pixelSize: 24 }
    Label { x: 408; width: 200; y: 66; horizontalAlignment: Text.AlignRight; text: "in 3:38, near 211°"; color: screen.dim }

    Canvas {
        id: curve

        // The batch so far, then where it is heading, as minutes and degrees.
        readonly property var gone: [[0, 200], [0.6, 130], [1.3, 96], [2.2, 98], [3.4, 116], [5, 142], [6.4, 164], [7.7, 178]]
        readonly property var ahead: [[7.7, 178], [9.67, 196], [11.33, 211]]

        function across(minutes) { return minutes / 12 * width; }
        function down(degrees) { return height - (degrees - 80) / 150 * height; }
        function trace(pen, points) {
            pen.beginPath();
            pen.moveTo(across(points[0][0]), down(points[0][1]));
            for (let i = 1; i < points.length - 1; i++) {
                const [x, y] = [across(points[i][0]), down(points[i][1])];
                const [nextX, nextY] = [across(points[i + 1][0]), down(points[i + 1][1])];
                const last = i === points.length - 2;
                pen.quadraticCurveTo(x, y, last ? nextX : (x + nextX) / 2, last ? nextY : (y + nextY) / 2);
            }
        }

        x: 32
        y: 138
        width: 576
        height: 232
        onPaint: {
            const pen = getContext("2d");
            const now = across(7.7);
            pen.fillStyle = "#3a241b";
            trace(pen, gone);
            pen.lineTo(now, height);
            pen.lineTo(0, height);
            pen.fill();

            pen.lineWidth = 4;
            pen.lineCap = "round";
            pen.strokeStyle = screen.ember;
            trace(pen, gone);
            pen.stroke();

            pen.fillStyle = screen.ember;
            for (let step = 0; step <= 24; step++) {
                const minutes = 7.7 + (11.33 - 7.7) * step / 24;
                const degrees = minutes < 9.67 ? 178 + (minutes - 7.7) / 1.97 * 18 : 196 + (minutes - 9.67) / 1.66 * 15;
                pen.beginPath();
                pen.arc(across(minutes), down(degrees), 1.6, 0, Math.PI * 2);
                pen.fill();
            }
            pen.fillStyle = screen.ink;
            pen.beginPath();
            pen.arc(now, down(178), 7, 0, Math.PI * 2);
            pen.fill();

            pen.fillStyle = "#5a4a41";
            pen.fillRect(across(9.67), down(196) + 12, 1, height - down(196) - 12);
            pen.fillStyle = screen.ink;
            pen.fillRect(across(11.33) - 1, down(211) + 12, 2, height - down(211) - 12);
        }
    }
    Rectangle { x: 32; y: 370; width: 576; height: 1; color: "#5a4a41" }
    Label { x: 32; y: 380; text: "Drying"; color: screen.dim }
    Label { x: 200; y: 380; text: "Browning, up 9° a minute" }
    Label { x: 436; width: 120; y: 380; horizontalAlignment: Text.AlignLeft; text: "First crack" ; color: screen.dim }
    Label { x: 436; y: 402; text: "9:40"; color: screen.dim }
    Label { x: 548; width: 60; y: 380; horizontalAlignment: Text.AlignRight; text: "Out" }
    Label { x: 548; width: 60; y: 402; horizontalAlignment: Text.AlignRight; text: "11:20" }
}
