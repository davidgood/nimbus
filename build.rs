use cxx_qt_build::{CxxQtBuilder, QmlModule};

fn main() {
    CxxQtBuilder::new_qml_module(QmlModule::new("com.programminggoody.nimbus").qml_files([
        "src/qml/Main.qml",
        "src/qml/components/Sidebar.qml",
        "src/qml/pages/FilePage.qml",
    ]))
    .file("src/bridge/drive_controller.rs")
    .build();
}


