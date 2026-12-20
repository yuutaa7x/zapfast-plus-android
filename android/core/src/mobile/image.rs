//! Image DTO shared between core workers and mobile platform adapters.
//!
//! Desktop builds keep using `egui::ColorImage`; mobile builds use an
//! egui-free type with the same role.

#[cfg(feature = "desktop")]
pub use egui::{Color32, ColorImage};

/// Straight-alpha RGB colour for mobile builds.
#[cfg(not(feature = "desktop"))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Color32(pub [u8; 4]);

#[cfg(not(feature = "desktop"))]
impl Color32 {
    pub const fn from_rgb(r: u8, g: u8, b: u8) -> Self {
        Self([r, g, b, 255])
    }

    /// Converts straight-alpha RGBA to the premultiplied bytes `egui` stores.
    pub fn from_rgba_unmultiplied(r: u8, g: u8, b: u8, a: u8) -> Self {
        let premultiply = |channel: u8| (channel as f32 * a as f32 / 255.0 + 0.5) as u8;
        Self([premultiply(r), premultiply(g), premultiply(b), a])
    }

    pub const fn to_array(self) -> [u8; 4] {
        self.0
    }
}

/// RGBA pixels with their dimensions.
#[cfg(not(feature = "desktop"))]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ColorImage {
    pub size: [usize; 2],
    pub pixels: Vec<Color32>,
}

#[cfg(not(feature = "desktop"))]
impl ColorImage {
    fn check_len(size: [usize; 2], rgba: &[u8]) {
        assert_eq!(
            rgba.len(),
            size[0] * size[1] * 4,
            "ColorImage pixel buffer does not match its size"
        );
    }

    pub fn from_rgba_premultiplied(size: [usize; 2], rgba: &[u8]) -> Self {
        Self::check_len(size, rgba);
        Self {
            size,
            pixels: rgba
                .as_chunks::<4>()
                .0
                .iter()
                .map(|pixel| Color32(*pixel))
                .collect(),
        }
    }

    pub fn from_rgba_unmultiplied(size: [usize; 2], rgba: &[u8]) -> Self {
        Self::check_len(size, rgba);
        Self {
            size,
            pixels: rgba
                .as_chunks::<4>()
                .0
                .iter()
                .map(|pixel| {
                    Color32::from_rgba_unmultiplied(pixel[0], pixel[1], pixel[2], pixel[3])
                })
                .collect(),
        }
    }

    pub fn filled(size: [usize; 2], color: Color32) -> Self {
        Self {
            size,
            pixels: vec![color; size[0] * size[1]],
        }
    }
}
