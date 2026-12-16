//! A composition: several pictures placed on one canvas.

use crate::Size;
use crate::tmp::{DocumentPath, ItemName, ItemRef, Position};

/// One picture placed on a composition's canvas.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Placement {
    /// The picture placed here.
    pub item: ItemRef,
    /// Where on the canvas the picture starts.
    pub position: Position,
}

impl Placement {
    /// Reads a placement written in the document at `path`.
    pub(crate) fn from_json_value(
        path: &DocumentPath,
        value: nojson::RawJsonValue<'_, '_>,
    ) -> Result<Self, nojson::JsonParseError> {
        crate::check_members(value, &["item", "x", "y"])?;
        let item = ItemRef::from_json_member(path, value, "item")?;
        let position = Position::from_members(value)?;
        Ok(Self { item, position })
    }

    /// Writes the placement as it is written in the document at `path`.
    pub(crate) fn fmt_json_value(
        &self,
        path: &DocumentPath,
        f: &mut nojson::JsonFormatter<'_, '_>,
    ) -> std::fmt::Result {
        f.object(|f| {
            self.item.fmt_json_member(path, f, "item")?;
            self.position.fmt_json_members(f)
        })
    }
}

/// Several pictures overlaid in space into one picture.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Composition {
    /// The name the composition is defined under.
    pub name: ItemName,
    /// The size of the canvas, in cells.
    pub size: Size,
    /// The pictures placed on the canvas, back to front. Never omitted,
    /// even when empty.
    pub placements: Vec<Placement>,
}

impl Composition {
    /// Reads a composition written in the document at `path`.
    pub(crate) fn from_json_value(
        path: &DocumentPath,
        value: nojson::RawJsonValue<'_, '_>,
    ) -> Result<Self, nojson::JsonParseError> {
        crate::check_members(value, &["type", "name", "width", "height", "placements"])?;
        let name = ItemName::from_json_member(path, value)?;
        let size = Size::from_members(value)?;
        let placements = value
            .to_member("placements")?
            .required()?
            .to_array()?
            .map(|value| Placement::from_json_value(path, value))
            .collect::<Result<Vec<_>, _>>()?;
        Ok(Self {
            name,
            size,
            placements,
        })
    }

    /// Writes the composition's members as they are written in the
    /// document at `path`.
    pub(crate) fn fmt_json_members(
        &self,
        path: &DocumentPath,
        f: &mut nojson::JsonObjectFormatter<'_, '_, '_>,
    ) -> std::fmt::Result {
        self.name.fmt_json_member(f)?;
        self.size.fmt_members(f)?;
        f.member(
            "placements",
            nojson::json(|f| {
                f.array(|f| {
                    for placement in &self.placements {
                        f.element(nojson::json(|f| placement.fmt_json_value(path, f)))?;
                    }
                    Ok(())
                })
            }),
        )
    }
}
