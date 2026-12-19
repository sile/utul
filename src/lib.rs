//! A pixel-art language: documents, pictures, and the frames they paint.

#![warn(missing_docs)]
#![forbid(unsafe_code)]

/// The version of the format this crate reads.
pub const FORMAT_VERSION: &str = "0.1";

mod alias;
mod composition;
mod document;
mod frame;
mod item;
mod item_ref;
mod json;
mod name;
mod paint;
mod palette;
mod picture;
mod position;
mod rendering;
mod shape;
mod sprite;
mod ticks;
mod tilemap;
mod timeline;
mod timescale;
mod tint;
mod transformation;
mod library;

pub use alias::Alias;
pub use composition::{Composition, Placement};
pub use document::{Document, DocumentError};
pub use frame::{Frame, Rgba};
pub use item::{Item, ItemKind, ReferentKind};
pub use item_ref::{DocumentPath, ItemRef};
pub use json::check_members;
pub use name::{ClassName, ItemName};
pub use palette::{Palette, PaletteColor};
pub use picture::PictureInfo;
pub use position::Position;
pub use rendering::Rendering;
pub use shape::Size;
pub use sprite::{Colors, SpriteItem, SpriteLine, SpritePixel, SpritePixels};
pub use ticks::Ticks;
pub use tilemap::{TileLine, TileLines, Tilemap};
pub use timeline::{Timeline, TimelineFrame};
pub use timescale::Timescale;
pub use tint::Tint;
pub use transformation::{Clip, Op, Transformation};
pub use library::Library;
