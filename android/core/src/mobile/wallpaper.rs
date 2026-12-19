//! Mobile wallpaper boundary.
//!
//! Android will store and render wallpapers through its own UI layer, so the
//! desktop image pipeline is replaced by a fail-closed import stub for now.

use std::path::{Path, PathBuf};

/// Decoded custom wallpaper image. Mobile keeps no desktop texture state yet.
#[derive(Default)]
pub struct CustomImage;

/// Stores a user-selected wallpaper image. Not wired on mobile yet.
pub fn import(_source: &Path, _state: &Path) -> Result<PathBuf, String> {
    Err("wallpaper import is not available on this platform yet".to_owned())
}

/// Deletes ZapFast's copy of the wallpaper image.
pub fn remove(_state: &Path) {}
