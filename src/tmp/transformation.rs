//! A transformation: a picture derived from another by a sequence of
//! operations.

use crate::Size;
use crate::tmp::{DocumentPath, ItemName, ItemRef, Position};

/// One operation a transformation applies.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Op {
    /// `clip`: keeps a rectangle of the picture, padding it where the
    /// rectangle lies outside.
    Clip(Clip),
}

impl Op {
    /// Reads an operation written in the document at `path`.
    pub(crate) fn from_json_value(
        path: &DocumentPath,
        value: nojson::RawJsonValue<'_, '_>,
    ) -> Result<Self, nojson::JsonParseError> {
        let op = value
            .to_member("op")?
            .required()?
            .to_unquoted_string_str()?;
        match op.as_ref() {
            "clip" => {
                crate::check_members(value, &["op", "x", "y", "width", "height"])?;
                Ok(Self::Clip(Clip::from_json_value(path, value)?))
            }
            _ => Err(value.invalid(format!("`{op}` is not an operation"))),
        }
    }

    /// Writes the operation as it is written in the document at `path`.
    pub(crate) fn fmt_json_value(
        &self,
        path: &DocumentPath,
        f: &mut nojson::JsonFormatter<'_, '_>,
    ) -> std::fmt::Result {
        match self {
            Self::Clip(clip) => clip.fmt_json_value(path, f),
        }
    }
}

/// Keeps a rectangle of the picture, with the picture's top-left corner at
/// `(0, 0)`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Clip {
    /// Where the rectangle starts, with the picture's top-left corner at
    /// `(0, 0)`.
    pub position: Position,
    /// The size of the rectangle.
    pub size: Size,
}

impl Clip {
    /// Reads a clip written in the document at `path`.
    pub(crate) fn from_json_value(
        _path: &DocumentPath,
        value: nojson::RawJsonValue<'_, '_>,
    ) -> Result<Self, nojson::JsonParseError> {
        Ok(Self {
            position: Position::from_members(value)?,
            size: Size::from_members(value)?,
        })
    }

    /// Writes the clip as it is written in the document at `path`.
    pub(crate) fn fmt_json_value(
        &self,
        _path: &DocumentPath,
        f: &mut nojson::JsonFormatter<'_, '_>,
    ) -> std::fmt::Result {
        f.object(|f| {
            f.member("op", "clip")?;
            self.position.fmt_json_members(f)?;
            self.size.fmt_members(f)?;
            Ok(())
        })
    }
}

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
            ops: value
                .to_member("ops")?
                .required()?
                .to_array()?
                .map(|value| Op::from_json_value(path, value))
                .collect::<Result<Vec<_>, _>>()?,
        })
    }

    /// Writes the transformation's members as they are written in the
    /// document at `path`.
    pub(crate) fn fmt_json_members(
        &self,
        path: &DocumentPath,
        f: &mut nojson::JsonObjectFormatter<'_, '_, '_>,
    ) -> std::fmt::Result {
        self.name.fmt_json_member(f)?;
        self.item.fmt_json_member(path, f, "item")?;
        f.member(
            "ops",
            nojson::json(|f| {
                f.array(|f| {
                    for op in &self.ops {
                        f.element(nojson::json(|f| op.fmt_json_value(path, f)))?;
                    }
                    Ok(())
                })
            }),
        )
    }
}
