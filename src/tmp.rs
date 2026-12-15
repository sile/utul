//! Names an item is written under.
//!
//! These are the shapes being rewritten; they stay here, under the same
//! layout as `lib.rs`, until they are settled and moved into `src/`.

pub mod alias;
pub mod item_ref;
pub mod name;

pub use alias::Alias;
pub use crate::DocumentPath;
pub use item_ref::ItemRef;
pub use name::ItemName;
