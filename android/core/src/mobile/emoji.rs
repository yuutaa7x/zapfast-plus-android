//! Emoji style DTO shared with settings/model code on mobile.

use serde::{Deserialize, Serialize};

/// Visual style used to render emoji across the interface.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EmojiStyle {
    #[default]
    System,
    Noto,
    Monochrome,
    Twemoji,
    OpenMoji,
    Apple,
    Facebook,
    CustomDir,
}
