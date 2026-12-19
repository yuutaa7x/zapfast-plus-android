//! Native file-picker boundary for shared core workers.
//!
//! Desktop builds use `rfd`; mobile builds return "cancelled" until the
//! Android picker adapter is wired through JNI.

#[cfg(feature = "desktop")]
pub use rfd::FileDialog;

#[cfg(not(feature = "desktop"))]
#[derive(Clone, Debug, Default)]
pub struct FileDialog;

#[cfg(not(feature = "desktop"))]
impl FileDialog {
    pub fn new() -> Self {
        Self
    }

    pub fn set_title(self, _title: impl AsRef<str>) -> Self {
        self
    }

    pub fn set_file_name(self, _file_name: impl AsRef<str>) -> Self {
        self
    }

    pub fn set_directory(self, _directory: impl Into<std::path::PathBuf>) -> Self {
        self
    }

    pub fn add_filter(self, _name: impl AsRef<str>, _extensions: &[&str]) -> Self {
        self
    }

    pub fn pick_files(self) -> Option<Vec<std::path::PathBuf>> {
        None
    }

    pub fn pick_file(self) -> Option<std::path::PathBuf> {
        None
    }

    pub fn pick_folder(self) -> Option<std::path::PathBuf> {
        None
    }

    pub fn save_file(self) -> Option<std::path::PathBuf> {
        None
    }
}
