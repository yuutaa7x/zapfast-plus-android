//! Mobile platform abstractions and shared DTOs.

pub mod account_registry;
pub mod archive_keys;
pub mod archive_smoke;
pub mod attachment;

/// Shared message page size. Desktop reads it from the UI module.
#[cfg(feature = "desktop")]
pub const PAGE: usize = crate::app::PAGE;
#[cfg(not(feature = "desktop"))]
pub const PAGE: usize = 60;

pub mod audio;
pub mod browser;
pub mod dialog;
pub mod emoji;
pub mod image;
pub mod markup;
pub mod opener;
pub mod qr;
pub mod session;
pub mod waker;
pub mod wallpaper;
