//! A reference to an item, in the document the reference is written in.

use crate::tmp::ItemName;

pub use crate::DocumentPath;

/// A reference to an item: the name it is known by, in the document it is
/// written in.
///
/// A reference does not say whether the item is in the document being read
/// or in another one: the [`ItemName`] already carries the document.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ItemRef(ItemName);

impl ItemRef {
    /// Makes a reference that names `name`.
    pub fn new(name: ItemName) -> Self {
        Self(name)
    }

    /// The name the reference names, in the document it is written in.
    pub fn name(&self) -> &ItemName {
        &self.0
    }

    /// The document the item is written in.
    pub fn path(&self) -> &DocumentPath {
        self.0.path()
    }
}
