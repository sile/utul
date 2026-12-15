//! A transformation: a picture derived from another by a sequence of
//! operations.

use crate::tmp::{DocumentPath, ItemName, ItemRef};

pub use crate::{Clip, Op};

/// A picture derived from another by a sequence of operations.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Transformation {
    /// The name the transformation is defined under.
    pub name: ItemName,
    /// The picture the operations are applied to.
    pub item: ItemRef,
    /// The operations, applied in order.
    pub ops: Vec<Op>,
}

impl Transformation {
    /// Reads a transformation written in the document at `path`.
    pub(crate) fn from_json_value(
        path: &DocumentPath,
        value: nojson::RawJsonValue<'_, '_>,
    ) -> Result<Self, nojson::JsonParseError> {
        crate::check_members(value, &["type", "name", "item", "ops"])?;
        Ok(Self {
            name: ItemName::from_json_member(path, value)?,
            item: ItemRef::from_json_member(path, value, "item")?,
            ops: value.to_member("ops")?.required()?.try_into()?,
        })
    }

    /// Writes the transformation's members as they are written in the
    /// document at `path`.
    pub(crate) fn fmt_members(
        &self,
        path: &DocumentPath,
        f: &mut nojson::JsonObjectFormatter<'_, '_, '_>,
    ) -> std::fmt::Result {
        self.name.fmt_json_member(f)?;
        self.item.fmt_json_member(path, f, "item")?;
        f.member("ops", &self.ops)
    }
}
