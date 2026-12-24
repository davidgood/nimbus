import QtQuick
import QtQuick.Layouts
import QtQuick.Controls as Controls
import org.kde.kirigami as Kirigami

Rectangle {
    id: sidebar

    Kirigami.Theme.colorSet: Kirigami.Theme.View
    Kirigami.Theme.inherit: false

    color: Kirigami.Theme.backgroundColor

    property string currentSection: "My Files"

    signal sectionSelected(string section)

    ColumnLayout {
        anchors.fill: parent
        anchors.margins: Kirigami.Units.largeSpacing

        spacing: Kirigami.Units.smallSpacing

        RowLayout {
            Kirigami.Icon {
                source: "folder-cloud"

                Layout.preferredWidth: 36
                Layout.preferredHeight: 36
            }

            Kirigami.Heading {
                text: "Nimbus"
                level: 1
            }
        }

        Controls.Label {
            text: drive.connected
                ? "Proton Drive connected"
                : "Proton Drive — Demo mode"

            opacity: 0.7
            font.pointSize: Kirigami.Theme.smallFont.pointSize
        }

        Controls.Button {
            text: "Connect account"
            icon.name: "network-connect"

            visible: !drive.connected
            Layout.fillWidth: true

            onClicked: drive.connectAccount()
        }

        Kirigami.Separator {
            Layout.fillWidth: true
            Layout.topMargin: Kirigami.Units.largeSpacing
            Layout.bottomMargin: Kirigami.Units.smallSpacing
        }

        Repeater {
            model: [
                { name: "My Files", icon: "folder" },
                { name: "Recent", icon: "document-open-recent" },
                { name: "Shared with me", icon: "folder-publicshare" },
                { name: "Photos", icon: "folder-pictures" },
                { name: "Trash", icon: "user-trash" }
            ]

            delegate: Controls.ItemDelegate {
                required property var modelData

                Layout.fillWidth: true

                text: modelData.name
                icon.name: modelData.icon

                highlighted:
                    sidebar.currentSection === modelData.name

                onClicked:
                    sidebar.sectionSelected(modelData.name)
            }
        }

        Kirigami.Separator {
            Layout.fillWidth: true
            Layout.topMargin: Kirigami.Units.largeSpacing
        }

        Kirigami.Heading {
            text: "Synchronization"
            level: 4
            opacity: 0.7
        }

        Repeater {
            model: [
                { name: "Sync folders", icon: "folder-sync" },
                { name: "Transfers", icon: "view-download" },
                { name: "Activity", icon: "view-history" }
            ]

            delegate: Controls.ItemDelegate {
                required property var modelData

                Layout.fillWidth: true

                text: modelData.name
                icon.name: modelData.icon

                highlighted:
                    sidebar.currentSection === modelData.name

                onClicked:
                    sidebar.sectionSelected(modelData.name)
            }
        }

        Item {
            Layout.fillHeight: true
        }

        Kirigami.Separator {
            Layout.fillWidth: true
        }

        Controls.Label {
            text: "Storage"
            font.bold: true
        }

        Controls.ProgressBar {
            Layout.fillWidth: true
            from: 0
            to: 500
            value: 175
        }

        Controls.Label {
            text: "175 GB of 500 GB (demo)"
            opacity: 0.7
        }

        Controls.ItemDelegate {
            Layout.fillWidth: true

            text: "Settings"
            icon.name: "settings-configure"

            highlighted:
                sidebar.currentSection === "Settings"

            onClicked:
                sidebar.sectionSelected("Settings")
        }
    }
}