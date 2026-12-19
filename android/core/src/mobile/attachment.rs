//! Staged-attachment DTOs and view-once media checks shared with core code.

#[cfg(feature = "desktop")]
pub use crate::app::{AttachmentId, ComposerMention};

#[cfg(not(feature = "desktop"))]
pub type AttachmentId = u64;

#[cfg(not(feature = "desktop"))]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ComposerMention {
    pub id: String,
    pub name: String,
}

#[cfg(feature = "desktop")]
pub fn is_view_once_media_file(path: &std::path::Path) -> bool {
    crate::app::Pending::is_view_once_media_file(path)
}

#[cfg(not(feature = "desktop"))]
pub fn is_view_once_media_file(path: &std::path::Path) -> bool {
    let photo = mime_guess2::from_path(path)
        .first_raw()
        .is_some_and(|mime| matches!(mime, "image/jpeg" | "image/png" | "image/webp"));
    photo || crate::backend::status_publisher::is_video_path(path)
}
