import QtQuick
import QtQuick.Layouts
import QtQuick.Controls as Controls
import org.kde.kirigami as Kirigami

Item {
    id: filesPage

    ColumnLayout {
        anchors.fill: parent
        anchors.margins: Kirigami.Units.largeSpacing

        spacing: Kirigami.Units.largeSpacing

        // Breadcrumb navigation
        RowLayout {
            Layout.fillWidth: true

            Controls.ToolButton {
                icon.name: "go-up"

                enabled: drive.currentPath !== "/my-files"

                onClicked: drive.navigateUp()

                Controls.ToolTip.visible: hovered
                Controls.ToolTip.text: "Parent folder"
            }

            Repeater {
                model: drive.currentPath.split("/")
                    .filter(part => part.length > 0)

                delegate: RowLayout {
                    required property string modelData
                    required property int index

                    Controls.Label {
                        visible: index > 0
                        text: "/"
                        opacity: 0.5
                    }

                    Controls.ToolButton {
                        text: modelData === "my-files"
                            ? "My Files"
                            : modelData

                        onClicked: {
                            const parts =
                                drive.currentPath.split("/")
                                    .filter(p => p.length > 0)

                            drive.navigate(
                                "/" + parts.slice(0, index + 1)
                                    .join("/")
                            )
                        }
                    }
                }
            }

            Item {
                Layout.fillWidth: true
            }

            Controls.ToolButton {
                icon.name: "view-refresh"

                onClicked: drive.refresh()

                Controls.ToolTip.visible: hovered
                Controls.ToolTip.text: "Refresh"
            }
        }

        Kirigami.Heading {
            level: 1

            text: drive.currentPath === "/my-files"
                ? "My Files"
                : drive.currentPath.split("/").pop()
        }

        // File operations
        RowLayout {
            Layout.fillWidth: true

            Controls.Button {
                text: "Upload"
                icon.name: "document-import"
                enabled: drive.connected
            }

            Controls.Button {
                text: "New folder"
                icon.name: "folder-new"
                enabled: drive.connected
            }

            Controls.Button {
                text: "Download"
                icon.name: "document-export"
                enabled: drive.connected
                    && fileList.currentIndex >= 0
            }

            Item {
                Layout.fillWidth: true
            }

            Controls.TextField {
                id: searchField

                placeholderText: "Filter files..."
                Layout.preferredWidth: 220
            }
        }

        // Column headings
        RowLayout {
            Layout.fillWidth: true

            Controls.Label {
                text: "Name"
                font.bold: true
                Layout.fillWidth: true
                Layout.leftMargin: 12
            }

            Controls.Label {
                text: "Modified"
                font.bold: true
                Layout.preferredWidth: 150
            }

            Controls.Label {
                text: "Size"
                font.bold: true
                Layout.preferredWidth: 100
            }
        }

        Kirigami.Separator {
            Layout.fillWidth: true
        }

        // File listing
        ListView {
            id: fileList

            Layout.fillWidth: true
            Layout.fillHeight: true

            clip: true
            currentIndex: -1

            model: drive.files.filter(
                    file => file.name.toLowerCase().includes(
                    searchField.text.toLowerCase()
                )
            )

            Controls.ScrollBar.vertical:
                Controls.ScrollBar {}

            delegate: Controls.ItemDelegate {
                id: fileDelegate

                required property var modelData
                required property int index

                width: ListView.view.width
                height: 48

                highlighted:
                    fileList.currentIndex === index

                onClicked:
                    fileList.currentIndex = index

                onDoubleClicked: {
                    if (modelData.directory) {
                        drive.navigate(
                            drive.currentPath
                            + "/"
                            + modelData.name
                        )
                    }
                }

                contentItem: RowLayout {
                    spacing: Kirigami.Units.largeSpacing

                    Kirigami.Icon {
                        source: fileDelegate.modelData.icon

                        Layout.preferredWidth: 28
                        Layout.preferredHeight: 28
                    }

                    Controls.Label {
                        text: fileDelegate.modelData.name

                        elide: Text.ElideRight
                        Layout.fillWidth: true
                    }

                    Controls.Label {
                        text: fileDelegate.modelData.modified

                        opacity: 0.7
                        Layout.preferredWidth: 150
                    }

                    Controls.Label {
                        text: fileDelegate.modelData.size

                        opacity: 0.7
                        Layout.preferredWidth: 100
                    }
                }
            }

            Kirigami.PlaceholderMessage {
                anchors.centerIn: parent

                visible: fileList.count === 0

                icon.name: "folder"
                text: "No files"
                explanation: "This folder is empty or no files match."
            }
        }
    }
}