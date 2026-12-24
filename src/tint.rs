//! A tint: marks the pictures under it as part of a color space.

use crate::DocumentPath;
use crate::ItemName;
use crate::ItemRef;

/// Marks the picture it holds, and everything inside it, as being under a
/// tint.
///
/// A tint is a name, not a color: a palette decides what, if anything, the
/// name does. Nesting is allowed, and every tint applies; where palettes
/// disagree, the palette's painting order decides. A tint changes neither
/// the size nor the length of what it holds.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Tint {
    /// The name the tint is defined under.
    pub name: ItemName,
    /// The picture the tint marks.
    pub item: ItemRef,
}

impl Tint {
    /// Reads a tint written in the document at `path`.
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

    /// Writes the tint's members as they are written in the document at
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
