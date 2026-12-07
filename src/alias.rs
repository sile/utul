//! An alias: a second name for an item.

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

impl<'text, 'raw> TryFrom<nojson::RawJsonValue<'text, 'raw>> for Alias {
    type Error = nojson::JsonParseError;

    fn try_from(value: nojson::RawJsonValue<'text, 'raw>) -> Result<Self, Self::Error> {
        crate::check_members(value, &["type", "name", "item"])?;
        Ok(Self {
            name: value.to_member("name")?.required()?.try_into()?,
            item: value.to_member("item")?.required()?.try_into()?,
        })
    }
}

impl Alias {
    /// Writes the alias' members into `f`.
    pub fn fmt_members(&self, f: &mut nojson::JsonObjectFormatter<'_, '_, '_>) -> std::fmt::Result {
        f.member("name", &self.name)?;
        f.member("item", &self.item)?;
        Ok(())
    }
}

impl nojson::DisplayJson for Alias {
    fn fmt(&self, f: &mut nojson::JsonFormatter<'_, '_>) -> std::fmt::Result {
        f.object(|f| self.fmt_members(f))
    }
}
