//! Mobile video metadata, poster, and transcode boundary.
//!
//! The desktop implementation decodes MP4 frames in-process and uses FFmpeg
//! for other inputs. Mobile builds do not ship FFmpeg; video preparation
//! reports "not available" until a mobile decoder/transcoder is wired.

use std::path::{Path, PathBuf};

/// What a video file says about itself, with a preview frame from its start.
#[derive(Clone, Debug)]
pub struct Poster {
    pub picture: Option<image::RgbImage>,
    pub width: u32,
    pub height: u32,
    pub seconds: u32,
}

pub(crate) fn poster(_bytes: &[u8]) -> Option<Poster> {
    None
}

pub fn poster_file(_path: &Path) -> Option<Poster> {
    None
}

pub fn transcode_video_for_whatsapp(
    _source: &Path,
    _max_bytes: u64,
    _dest_dir: &Path,
) -> Result<PathBuf, String> {
    Err("video transcoding is not available on this platform yet".to_owned())
}
