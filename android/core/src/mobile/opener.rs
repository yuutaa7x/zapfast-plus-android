//! Opens files or folders in platform apps. The Android intent adapter is not
//! wired yet, so callers receive an explicit error.

use std::path::Path;

pub fn open_or_reveal(_path: &Path) -> Result<(), String> {
    Err("opening files is not available on this platform yet".to_owned())
}
