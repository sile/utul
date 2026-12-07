//! A composition: several pictures placed on one canvas.

use crate::ItemName;
use crate::ItemRef;

/// One picture placed on a composition's canvas.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Placement {
    /// The picture placed here.
    pub item: ItemRef,
    /// How far right of the canvas' left edge the picture starts, in cells.
    /// Negative puts it partly or wholly outside the canvas.
    pub x: i32,
    /// How far down from the canvas' top edge the picture starts, in cells.
    /// Negative puts it partly or wholly outside the canvas.
    pub y: i32,
}

impl<'text, 'raw> TryFrom<nojson::RawJsonValue<'text, 'raw>> for Placement {
    type Error = nojson::JsonParseError;

    fn try_from(value: nojson::RawJsonValue<'text, 'raw>) -> Result<Self, Self::Error> {
        crate::check_members(value, &["item", "x", "y"])?;
        let item = value.to_member("item")?.required()?.try_into()?;
        let x = match value.to_member("x")?.optional() {
            Some(member) => member.try_into()?,
            None => 0,
        };
        let y = match value.to_member("y")?.optional() {
            Some(member) => member.try_into()?,
            None => 0,
        };
        Ok(Self { item, x, y })
    }
}

impl nojson::DisplayJson for Placement {
    fn fmt(&self, f: &mut nojson::JsonFormatter<'_, '_>) -> std::fmt::Result {
        f.object(|f| {
            f.member("item", &self.item)?;
            if self.x != 0 {
                f.member("x", self.x)?;
            }
            if self.y != 0 {
                f.member("y", self.y)?;
            }
            Ok(())
        })
    }
}

/// Several pictures overlaid in space into one picture.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Composition {
    /// The name the composition is defined under.
    pub name: ItemName,
    /// The width of the canvas, in cells.
    pub width: u32,
    /// The height of the canvas, in cells.
    pub height: u32,
    /// The pictures placed on the canvas, back to front. Never omitted,
    /// even when empty.
    pub placements: Vec<Placement>,
}

impl<'text, 'raw> TryFrom<nojson::RawJsonValue<'text, 'raw>> for Composition {
    type Error = nojson::JsonParseError;

    fn try_from(value: nojson::RawJsonValue<'text, 'raw>) -> Result<Self, Self::Error> {
        crate::check_members(value, &["type", "name", "width", "height", "placements"])?;
        let name = value.to_member("name")?.required()?.try_into()?;
        let width = value.to_member("width")?.required()?.try_into()?;
        let height = value.to_member("height")?.required()?.try_into()?;
        let placements = value.to_member("placements")?.required()?.try_into()?;
        Ok(Self {
            name,
            width,
            height,
            placements,
        })
    }
}

impl Composition {
    /// Writes the composition's members into `f`.
    pub fn fmt_members(&self, f: &mut nojson::JsonObjectFormatter<'_, '_, '_>) -> std::fmt::Result {
        f.member("name", &self.name)?;
        f.member("width", self.width)?;
        f.member("height", self.height)?;
        f.member("placements", &self.placements)?;
        Ok(())
    }
}

impl nojson::DisplayJson for Composition {
    fn fmt(&self, f: &mut nojson::JsonFormatter<'_, '_>) -> std::fmt::Result {
        f.object(|f| self.fmt_members(f))
    }
}
