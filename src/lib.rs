//! A pixel-art language: documents, pictures, and the frames they paint.
//!
//! The language itself is written down in the `SPEC.md` next to this
//! crate's root, and the same text is handed out as [`SPEC`], so a caller
//! can show it without reaching for the file.

#![warn(missing_docs)]
#![forbid(unsafe_code)]

/// Compiles the example in `README.md` as a doctest, so it cannot drift away
/// from the API.
#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct ReadmeDoctests;

/// The version of the format this crate reads.
pub const FORMAT_VERSION: &str = "0.1";

/// The language this crate reads, as written in [`SPEC.md`].
///
/// `SPEC.md` is the authority: it says how a document is shaped and what
/// every item means. This constant is that file, word for word, so a
/// caller can show it — in a help screen, in an editor, in error output —
/// without knowing where the file lives.
///
/// [`SPEC.md`]: https://github.com/sile/utul/blob/main/SPEC.md
pub const SPEC: &str = include_str!("../SPEC.md");

mod alias;
mod composition;
mod document;
mod effect;
mod frame;
mod item;
mod item_ref;
mod json;
mod library;
mod name;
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

pub use alias::Alias;
pub use composition::{Composition, Placement};
pub use document::{Document, DocumentError};
pub use effect::{Clip, Effect, Op};
pub use frame::{Frame, Rgba};
pub use item::{Item, ItemKind, ReferentKind};
pub use item_ref::{DocumentPath, ItemRef};
pub use json::check_members;
// The layout helper is the crate's own: it is not part of the public API.
pub(crate) use json::one_line;
pub use library::Library;
pub use name::{ClassName, ItemName};
pub use palette::{Palette, PaletteColor};
pub use picture::PictureInfo;
pub use position::Position;
pub use rendering::Rendering;
pub use shape::Size;
pub use sprite::{Colors, Sprite, SpriteLine, SpritePixel, SpritePixels};
pub use ticks::Ticks;
pub use tilemap::{TileLine, TileLines, Tilemap};
pub use timeline::{Timeline, TimelineFrame};
pub use timescale::Timescale;
pub use tint::Tint;
