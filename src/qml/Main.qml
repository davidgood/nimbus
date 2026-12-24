import com.programminggoody.nimbus
import QtQuick
import QtQuick.Layouts
import QtQuick.Controls as Controls
import org.kde.kirigami as Kirigami
import "components"
import "pages"

Kirigami.ApplicationWindow {
    id: root
    DriveController { id: drive }

    width: 1200
    height: 800

    minimumWidth: 800
    minimumHeight: 500

    visible: true
    title: i18nc("@title:window", "Nimbus")

    property string currentSection: "My Files"

    pageStack.globalToolBar.style:
        Kirigami.ApplicationHeaderStyle.None

    pageStack.initialPage: Kirigami.Page {
        padding: 0

        RowLayout {
            anchors.fill: parent
            spacing: 0

            Sidebar {
                Layout.preferredWidth: 230
                Layout.fillHeight: true

                currentSection: root.currentSection

                onSectionSelected: function(section) {
                    root.currentSection = section

                    if (section === "My Files")
                        drive.navigate("/my-files")
                }
            }

            Kirigami.Separator {
                Layout.fillHeight: true
            }

            ColumnLayout {
                Layout.fillWidth: true
                Layout.fillHeight: true
                spacing: 0

                FilePage {
                    visible:
                        root.currentSection === "My Files"

                    Layout.fillWidth: true
                    Layout.fillHeight: true
                }

                Item {
                    visible:
                        root.currentSection !== "My Files"

                    Layout.fillWidth: true
                    Layout.fillHeight: true

                    Kirigami.PlaceholderMessage {
                        anchors.centerIn: parent

                        icon.name: "folder-cloud"
                        text: root.currentSection
                        explanation: "Coming soon"
                    }
                }

                Kirigami.Separator {
                    Layout.fillWidth: true
                }

                Controls.ToolBar {
                    Layout.fillWidth: true

                    RowLayout {
                        anchors.fill: parent
                        anchors.margins:
                            Kirigami.Units.smallSpacing

                        Kirigami.Icon {
                           source: drive.connected
                                ? "network-connect"
                                : "network-disconnect"

                            Layout.preferredWidth:
                                Kirigami.Units.iconSizes.small

                            Layout.preferredHeight:
                                Kirigami.Units.iconSizes.small
                        }

                        Controls.Label {
                            text: drive.statusMessage
                        }

                        Item {
                            Layout.fillWidth: true
                        }

                        Controls.Label {
                            text: drive.files.length + " items"
                            opacity: 0.7
                        }
                    }
                }
            }
        }
    }
}
