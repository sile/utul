//! An alias: a second name for an item.

use crate::DocumentPath;
use crate::ItemName;
use crate::ItemRef;

/// Another name for an item.
///
/// An alias stands for its item wherever the item may be referred to by
/// name. It has no classes, and its name lives in the same namespace as
/// every other item.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Alias {
    /// The new name.
    pub name: ItemName,
    /// What the alias stands for.
    pub item: ItemRef,
}

impl Alias {
    /// Reads an alias written in the document at `path`.
    pub(crate) fn from_json_value(
        path: &DocumentPath,
        value: nojson::RawJsonValue<'_, '_>,
    ) -> Result<Self, nojson::JsonParseError> {
        crate::check_members(value, &["type", "name", "item"])?;
        Ok(Self {
            name: ItemName::from_json_member(path, value)?,
            item: ItemRef::from_json_member(path, value, "item")?,
        })
    }

    /// Writes the alias' members as they are written in the document at
    /// `path`.
    pub(crate) fn fmt_json_members(
        &self,
        path: &DocumentPath,
        f: &mut nojson::JsonObjectFormatter<'_, '_, '_>,
    ) -> core::fmt::Result {
        self.name.fmt_json_member(f)?;
        self.item.fmt_json_member(path, f, "item")
    }
}
