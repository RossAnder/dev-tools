import QtQuick

Rectangle {
    id: screen

    readonly property color dim: "#93a09c"
    readonly property color plain: "#e6ece9"
    readonly property color amber: "#f2b04a"
    readonly property int rideMinutes: 180
    readonly property int barWidth: 230
    readonly property int longest: 420

    width: 560
    height: 420
    color: "#161b1a"

    component Label: Text {
        font.family: "Liberation Sans"
        font.pixelSize: 16
        color: screen.plain
    }

    component LevelRow: Item {
        id: row
        property string name
        property int percent
        property int minutes
        property string lasts
        readonly property bool falls: minutes < screen.rideMinutes

        width: 496
        height: 52

        Label {
            anchors.verticalCenter: parent.verticalCenter
            text: row.name
            font.pixelSize: 17
        }
        Rectangle {
            x: 118
            anchors.verticalCenter: parent.verticalCenter
            width: Math.round(screen.barWidth * row.minutes / screen.longest)
            height: 16
            color: row.falls ? screen.amber : "#5f8f83"
        }
        Label {
            x: 366
            width: 50
            horizontalAlignment: Text.AlignRight
            anchors.verticalCenter: parent.verticalCenter
            text: row.percent + "%"
            color: screen.dim
        }
        Label {
            x: 426
            width: 70
            horizontalAlignment: Text.AlignRight
            anchors.verticalCenter: parent.verticalCenter
            text: row.lasts
            color: row.falls ? screen.amber : screen.plain
        }
    }

    Label { x: 32; y: 26; text: "Batteries"; font.pixelSize: 24 }
    Label { x: 32; y: 60; text: "Tonight's ride is 3 h 00"; color: screen.dim }

    Rectangle {
        x: 150 + Math.round(screen.barWidth * screen.rideMinutes / screen.longest)
        y: 100
        width: 1
        height: 216
        color: screen.dim
    }

    Column {
        x: 32
        y: 104
        LevelRow { name: "Rear light"; percent: 18; minutes: 70; lasts: "1 h 10" }
        LevelRow { name: "Camera"; percent: 55; minutes: 130; lasts: "2 h 10" }
        LevelRow { name: "Front light"; percent: 62; minutes: 260; lasts: "4 h 20" }
        LevelRow { name: "Radio"; percent: 74; minutes: 400; lasts: "6 h 40" }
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
