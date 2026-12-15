//! Names an item is written under.
//!
//! These are the shapes being rewritten; they stay here, under the same
//! layout as `lib.rs`, until they are settled and moved into `src/`.

pub mod alias;
pub mod composition;
pub mod item_ref;
pub mod name;
pub mod position;
pub mod tint;
pub mod transformation;

pub use alias::Alias;
pub use composition::{Composition, Placement};
pub use crate::DocumentPath;
pub use item_ref::ItemRef;
pub use name::ItemName;
pub use position::Position;
pub use tint::Tint;
pub use transformation::{Clip, Op, Transformation};
