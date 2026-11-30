//! A pixel-art language: documents, pictures, and the frames they paint.

#![warn(missing_docs)]
#![forbid(unsafe_code)]

mod frame;
mod name;
mod sprite;

pub use frame::{Frame, Rgba};
pub use name::{ClassName, ItemName};
pub use sprite::{Sprite, SpriteLine, SpritePixel, SpritePixels};
