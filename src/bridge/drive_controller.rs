use cxx_qt::CxxQtType;
use cxx_qt_lib::{QList, QString, QVariant};
use std::pin::Pin;

const ROOT: &str = "/home/";

#[cxx_qt::bridge]
mod ffi {
    unsafe extern "C++" {
        include!("cxx-qt-lib/qstring.h");
        type QString = cxx_qt_lib::QString;
        include!("cxx-qt-lib/core/qlist/qlist_QVariant.h");
        type QList_QVariant = cxx_qt_lib::QList<cxx_qt_lib::QVariant>;
    }

    #[auto_cxx_name]
    extern "RustQt" {
        #[qobject]
        #[qml_element = "DriveController"]
        #[qproperty(QString, current_path, READ, NOTIFY)]
        #[qproperty(QList_QVariant, files, READ, NOTIFY)]
        #[qproperty(bool, connected, READ, NOTIFY)]
        #[qproperty(QString, status_message, READ, NOTIFY)]
        type DriveControllerFFI = super::DriveController;

        #[qinvokable]
        fn navigate(self: Pin<&mut DriveControllerFFI>, path: &QString);
        #[qinvokable]
        fn navigate_up(self: Pin<&mut DriveControllerFFI>);
        #[qinvokable]
        fn refresh(self: Pin<&mut DriveControllerFFI>);
        #[qinvokable]
        fn connect_account(self: Pin<&mut DriveControllerFFI>);
    }
}

pub struct DriveController {
    current_path: QString,
    files: QList<QVariant>,
    connected: bool,
    status_message: QString,
}

impl Default for DriveController {
    fn default() -> Self {
        let home = std::env::home_dir()
            .unwrap_or_else(|| ROOT.into());

        Self {
            current_path: QString::from(home.to_string_lossy().as_ref()),
            files: QList::default(),
            connected: false,
            status_message: "Not connected".into(),
        }
    }
}

fn parent_path(path: &str) -> &str {
    match path.rsplit_once('/') {
        Some((parent, _)) if !parent.is_empty() => parent,
        _ => ROOT,
    }
}

impl ffi::DriveControllerFFI {
    fn navigate(mut self: Pin<&mut Self>, path: &QString) {
        if self.current_path() == path {
            return;
        }
        self.as_mut().rust_mut().current_path = path.clone();
        self.as_mut().current_path_changed();
        self.clear_files();
    }

    fn navigate_up(self: Pin<&mut Self>) {
        let path = self.current_path().to_string();
        self.navigate(&parent_path(&path).into());
    }

    fn refresh(mut self: Pin<&mut Self>) {
        self.as_mut().clear_files();
        self.set_status_message("Not connected");
    }

    fn connect_account(self: Pin<&mut Self>) {
        self.set_status_message("Proton Drive authentication not implemented");
    }

    fn set_status_message(mut self: Pin<&mut Self>, message: &str) {
        let message = QString::from(message);
        if self.status_message() != &message {
            self.as_mut().rust_mut().status_message = message;
            self.status_message_changed();
        }
    }

    fn clear_files(mut self: Pin<&mut Self>) {
        self.as_mut().rust_mut().files.clear();
        self.files_changed();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn navigating_up_stays_at_root() {
        assert_eq!(parent_path(ROOT), ROOT);
    }

    #[test]
    fn navigating_up_removes_only_the_last_folder() {
        assert_eq!(parent_path("/my-files/日本語/Photos"), "/my-files/日本語");
    }

    #[test]
    fn paths_without_a_parent_return_to_root() {
        assert_eq!(parent_path("Photos"), ROOT);
    }
}
