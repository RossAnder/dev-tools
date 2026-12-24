import QtQuick

Rectangle {
    id: screen

    readonly property color dim: "#93a09c"
    readonly property color plain: "#e6ece9"
    readonly property color amber: "#f2b04a"
    readonly property int rideMinutes: 180

    width: 560
    height: 420
    color: "#161b1a"

    component Label: Text {
        font.family: "Liberation Sans"
        font.pixelSize: 16
        color: screen.plain
    }

    component Gauge: Item {
        id: gauge
        property string name
        property int percent
        property int minutes
        property string lasts
        readonly property color mark: minutes < screen.rideMinutes ? screen.amber : "#5f8f83"

        width: 248
        height: 108

        Canvas {
            width: 92
            height: 92
            onPaint: {
                const pen = getContext("2d");
                const from = Math.PI * 0.75;
                pen.lineWidth = 8;
                pen.lineCap = "round";
                pen.strokeStyle = "#2b3633";
                pen.beginPath();
                pen.arc(46, 46, 40, from, from + Math.PI * 1.5);
                pen.stroke();
                pen.strokeStyle = gauge.mark;
                pen.beginPath();
                pen.arc(46, 46, 40, from, from + Math.PI * 1.5 * gauge.percent / 100);
                pen.stroke();
            }
        }
        Label {
            width: 92
            y: 34
            horizontalAlignment: Text.AlignHCenter
            text: gauge.percent + "%"
            font.pixelSize: 20
        }
        Label { x: 110; y: 22; text: gauge.name; font.pixelSize: 17 }
        Label { x: 110; y: 47; text: gauge.lasts; color: gauge.minutes < screen.rideMinutes ? screen.amber : screen.dim }
    }

    Label { x: 32; y: 26; text: "Batteries"; font.pixelSize: 24 }
    Label { x: 32; y: 60; text: "Tonight's ride is 3 h 00"; color: screen.dim }

    Grid {
        x: 32
        y: 108
        columns: 2
        rowSpacing: 6
        Gauge { name: "Rear light"; percent: 18; minutes: 70; lasts: "1 h 10" }
        Gauge { name: "Camera"; percent: 55; minutes: 130; lasts: "2 h 10" }
        Gauge { name: "Front light"; percent: 62; minutes: 260; lasts: "4 h 20" }
        Gauge { name: "Radio"; percent: 74; minutes: 400; lasts: "6 h 40" }
    }

    Rectangle {
        x: 32
        y: 340
        width: 496
        height: 48
        radius: 4
        color: "#2b3633"
        Label { anchors.centerIn: parent; text: "Charge the rear light" }
    }
}
