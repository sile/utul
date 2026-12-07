//! A tint: marks the pictures under it as part of a color space.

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

impl<'text, 'raw> TryFrom<nojson::RawJsonValue<'text, 'raw>> for Tint {
    type Error = nojson::JsonParseError;

    fn try_from(value: nojson::RawJsonValue<'text, 'raw>) -> Result<Self, Self::Error> {
        crate::check_members(value, &["type", "name", "item"])?;
        Ok(Self {
            name: value.to_member("name")?.required()?.try_into()?,
            item: value.to_member("item")?.required()?.try_into()?,
        })
    }
}

impl Tint {
    /// Writes the tint's members into `f`.
    pub fn fmt_members(&self, f: &mut nojson::JsonObjectFormatter<'_, '_, '_>) -> std::fmt::Result {
        f.member("name", &self.name)?;
        f.member("item", &self.item)?;
        Ok(())
    }
}

impl nojson::DisplayJson for Tint {
    fn fmt(&self, f: &mut nojson::JsonFormatter<'_, '_>) -> std::fmt::Result {
        f.object(|f| self.fmt_members(f))
    }
}
