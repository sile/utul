//! Names an item is written under.
//!
//! These are the shapes being rewritten; they stay here, under the same
//! layout as `lib.rs`, until they are settled and moved into `src/`.

pub mod alias;
pub mod composition;
pub mod document;
pub mod item;
pub mod item_ref;
pub mod name;
pub mod palette;
pub mod position;
pub mod rendering;
pub mod sprite;
pub mod tilemap;
pub mod timeline;
pub mod tint;
pub mod transformation;
pub mod workspace;

pub use crate::DocumentPath;
pub use alias::Alias;
pub use composition::{Composition, Placement};
pub use document::Document;
pub use item::Item;
pub use item_ref::ItemRef;
pub use name::ItemName;
pub use palette::{Palette, PaletteColor};
pub use position::Position;
pub use rendering::Rendering;
pub use sprite::SpriteItem;
pub use tilemap::{TileLine, TileLines, Tilemap};
pub use timeline::{Timeline, TimelineFrame};
pub use tint::Tint;
pub use transformation::{Clip, Op, Transformation};
pub use workspace::Workspace;
