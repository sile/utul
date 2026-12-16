//! One item of a document.

use crate::tmp::{
    Alias, Composition, DocumentPath, ItemName, Palette, Rendering, SpriteItem, Tilemap, Timeline,
    Tint, Transformation,
};

/// One item of a document, whichever kind it is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Item {
    /// `sprite`: a grid of ink and blank cells.
    Sprite(SpriteItem),
    /// `composition`: several pictures placed on one canvas.
    Composition(Composition),
    /// `transformation`: a picture derived from another by operations.
    Transformation(Transformation),
    /// `tilemap`: pictures tiled on a grid.
    Tilemap(Tilemap),
    /// `timeline`: pictures shown one after another in time.
    Timeline(Timeline),
    /// `alias`: a second name for an item.
    Alias(Alias),
    /// `palette`: the colors the two kinds of cell take.
    Palette(Palette),
    /// `tint`: marks the pictures under it as part of a color space.
    Tint(Tint),
    /// `rendering`: a picture with the settings it is drawn with.
    Rendering(Rendering),
}

impl Item {
    /// The name the item is written under.
    ///
    /// Every item has one, and the names of a document are shared: no two
    /// items in one document have the same name.
    pub fn name(&self) -> &ItemName {
        match self {
            Self::Sprite(sprite) => &sprite.name,
            Self::Composition(composition) => &composition.name,
            Self::Transformation(transformation) => &transformation.name,
            Self::Tilemap(tilemap) => &tilemap.name,
            Self::Timeline(timeline) => &timeline.name,
            Self::Alias(alias) => &alias.name,
            Self::Palette(palette) => &palette.name,
            Self::Tint(tint) => &tint.name,
            Self::Rendering(rendering) => &rendering.name,
        }
    }

    /// Reads an item written in the document at `path`.
    pub(crate) fn from_json_value(
        path: &DocumentPath,
        value: nojson::RawJsonValue<'_, '_>,
    ) -> Result<Self, nojson::JsonParseError> {
        let kind = value
            .to_member("type")?
            .required()?
            .to_unquoted_string_str()?;
        match kind.as_ref() {
            "sprite" => Ok(Self::Sprite(SpriteItem::from_json_value(path, value)?)),
            "composition" => Ok(Self::Composition(Composition::from_json_value(path, value)?)),
            "transformation" => Ok(Self::Transformation(Transformation::from_json_value(
                path, value,
            )?)),
            "tilemap" => Ok(Self::Tilemap(Tilemap::from_json_value(path, value)?)),
            "timeline" => Ok(Self::Timeline(Timeline::from_json_value(path, value)?)),
            "alias" => Ok(Self::Alias(Alias::from_json_value(path, value)?)),
            "palette" => Ok(Self::Palette(Palette::from_json_value(path, value)?)),
            "tint" => Ok(Self::Tint(Tint::from_json_value(path, value)?)),
            "rendering" => Ok(Self::Rendering(Rendering::from_json_value(path, value)?)),
            _ => Err(value.invalid(format!("`{kind}` is not an item type"))),
        }
    }

    /// Writes the item's members as they are written in the document at
    /// `path`.
    pub(crate) fn fmt_json_members(
        &self,
        path: &DocumentPath,
        f: &mut nojson::JsonObjectFormatter<'_, '_, '_>,
    ) -> std::fmt::Result {
        match self {
            Self::Sprite(sprite) => {
                f.member("type", "sprite")?;
                sprite.fmt_json_members(f)
            }
            Self::Composition(composition) => {
                f.member("type", "composition")?;
                composition.fmt_json_members(path, f)
            }
            Self::Transformation(transformation) => {
                f.member("type", "transformation")?;
                transformation.fmt_json_members(path, f)
            }
            Self::Tilemap(tilemap) => {
                f.member("type", "tilemap")?;
                tilemap.fmt_json_members(path, f)
            }
            Self::Timeline(timeline) => {
                f.member("type", "timeline")?;
                timeline.fmt_json_members(path, f)
            }
            Self::Alias(alias) => {
                f.member("type", "alias")?;
                alias.fmt_json_members(path, f)
            }
            Self::Palette(palette) => {
                f.member("type", "palette")?;
                palette.fmt_json_members(path, f)
            }
            Self::Tint(tint) => {
                f.member("type", "tint")?;
                tint.fmt_json_members(path, f)
            }
            Self::Rendering(rendering) => {
                f.member("type", "rendering")?;
                rendering.fmt_json_members(path, f)
            }
        }
    }
}
