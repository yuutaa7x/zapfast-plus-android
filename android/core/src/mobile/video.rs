//! Mobile video conversion boundary.
//!
//! The camera stub refuses capture, so frames are not delivered yet. The
//! conversion helpers keep the shared call pipeline compiling until a mobile
//! decoder path is connected.

use crate::mobile::image::{Color32, ColorImage};

pub(crate) fn rgb_image(
    _y: &[u8],
    _u: &[u8],
    _v: &[u8],
    _strides: (usize, usize, usize),
    _size: (usize, usize),
    out: (usize, usize),
    _turns: u8,
) -> ColorImage {
    ColorImage::filled(
        [out.0.max(1), out.1.max(1)],
        Color32::from_rgb(0, 0, 0),
    )
}

pub(crate) fn orientation_turns(orientation: u8) -> u8 {
    match orientation & 0x03 {
        1 => 3,
        2 => 2,
        3 => 1,
        _ => 0,
    }
}
