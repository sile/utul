//! A pixel-art language: documents, pictures, and the frames they paint.

#![warn(missing_docs)]
#![forbid(unsafe_code)]

mod composition;
mod frame;
mod item_ref;
mod name;
mod sprite;

pub use composition::{Composition, Placement};
pub use frame::{Frame, Rgba};
pub use item_ref::{DocumentPath, ItemRef};
pub use name::{ClassName, ItemName};
pub use sprite::{Sprite, SpriteLine, SpritePixel, SpritePixels};
