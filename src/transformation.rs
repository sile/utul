//! A transformation: a picture derived from another by a sequence of
//! operations.

use crate::ItemName;
use crate::ItemRef;

/// One operation a transformation applies.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Op {
    /// `clip`: keeps a rectangle of the picture, padding it where the
    /// rectangle lies outside.
    Clip(Clip),
}

impl<'text, 'raw> TryFrom<nojson::RawJsonValue<'text, 'raw>> for Op {
    type Error = nojson::JsonParseError;

    fn try_from(value: nojson::RawJsonValue<'text, 'raw>) -> Result<Self, Self::Error> {
        let op = value
            .to_member("op")?
            .required()?
            .to_unquoted_string_str()?;
        match op.as_ref() {
            "clip" => {
                crate::check_members(value, &["op", "x", "y", "width", "height"])?;
                Ok(Self::Clip(Clip::try_from(value)?))
            }
            _ => Err(value.invalid(format!("`{op}` is not an operation"))),
        }
    }
}

impl nojson::DisplayJson for Op {
    fn fmt(&self, f: &mut nojson::JsonFormatter<'_, '_>) -> std::fmt::Result {
        match self {
            Self::Clip(clip) => clip.fmt(f),
        }
    }
}

/// Keeps a rectangle of the picture, with the picture's top-left corner at
/// `(0, 0)`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Clip {
    /// How far right of the picture's left edge the rectangle starts.
    /// Negative starts it left of the picture.
    pub x: i32,
    /// How far down from the picture's top edge the rectangle starts.
    /// Negative starts it above the picture.
    pub y: i32,
    /// The width of the rectangle.
    pub width: u32,
    /// The height of the rectangle.
    pub height: u32,
}

impl<'text, 'raw> TryFrom<nojson::RawJsonValue<'text, 'raw>> for Clip {
    type Error = nojson::JsonParseError;

    fn try_from(value: nojson::RawJsonValue<'text, 'raw>) -> Result<Self, Self::Error> {
        Ok(Self {
            x: value.to_member("x")?.required()?.try_into()?,
            y: value.to_member("y")?.required()?.try_into()?,
            width: value.to_member("width")?.required()?.try_into()?,
            height: value.to_member("height")?.required()?.try_into()?,
        })
    }
}

impl nojson::DisplayJson for Clip {
    fn fmt(&self, f: &mut nojson::JsonFormatter<'_, '_>) -> std::fmt::Result {
        f.object(|f| {
            f.member("op", "clip")?;
            f.member("x", self.x)?;
            f.member("y", self.y)?;
            f.member("width", self.width)?;
            f.member("height", self.height)?;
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

impl<'text, 'raw> TryFrom<nojson::RawJsonValue<'text, 'raw>> for Transformation {
    type Error = nojson::JsonParseError;

    fn try_from(value: nojson::RawJsonValue<'text, 'raw>) -> Result<Self, Self::Error> {
        crate::check_members(value, &["type", "name", "item", "ops"])?;
        Ok(Self {
            name: value.to_member("name")?.required()?.try_into()?,
            item: value.to_member("item")?.required()?.try_into()?,
            ops: value.to_member("ops")?.required()?.try_into()?,
        })
    }
}

impl Transformation {
    /// Writes the transformation's members into `f`.
    pub fn fmt_members(&self, f: &mut nojson::JsonObjectFormatter<'_, '_, '_>) -> std::fmt::Result {
        f.member("name", &self.name)?;
        f.member("item", &self.item)?;
        f.member("ops", &self.ops)?;
        Ok(())
    }
}

impl nojson::DisplayJson for Transformation {
    fn fmt(&self, f: &mut nojson::JsonFormatter<'_, '_>) -> std::fmt::Result {
        f.object(|f| self.fmt_members(f))
    }
}
