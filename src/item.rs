//! One item of a document.

use crate::Alias;
use crate::Composition;
use crate::Palette;
use crate::Rendering;
use crate::Sprite;
use crate::Tilemap;
use crate::Timeline;
use crate::Tint;
use crate::Transformation;

/// Adds the path `item_ref` names, if it names another document.
fn add_path<'a>(
    item_ref: &'a crate::ItemRef,
    paths: &mut std::collections::BTreeSet<&'a crate::DocumentPath>,
) {
    if let Some(path) = item_ref.path() {
        paths.insert(path);
    }
}

/// One item of a document, whichever kind it is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Item {
    /// `sprite`: a grid of ink and blank cells.
    Sprite(Sprite),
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
    /// Adds the paths this item refers to into `paths`.
    ///
    /// Only the documents are collected, once each: a name in this document
    /// is not a path, and an item naming the same document twice adds it
    /// once.
    pub(crate) fn add_paths<'a>(
        &'a self,
        paths: &mut std::collections::BTreeSet<&'a crate::DocumentPath>,
    ) {
        match self {
            Self::Sprite(_) => {}
            Self::Composition(composition) => {
                for placement in &composition.placements {
                    add_path(&placement.item, paths);
                }
            }
            Self::Transformation(transformation) => add_path(&transformation.item, paths),
            Self::Tilemap(tilemap) => {
                for line in tilemap.tiles.lines() {
                    for tile in line.tiles() {
                        add_path(tile, paths);
                    }
                }
            }
            Self::Timeline(timeline) => {
                for frame in &timeline.frames {
                    add_path(&frame.item, paths);
                }
            }
            Self::Alias(alias) => add_path(&alias.item, paths),
            Self::Palette(_) => {}
            Self::Tint(tint) => add_path(&tint.item, paths),
            Self::Rendering(rendering) => {
                add_path(&rendering.item, paths);
                for palette in &rendering.palettes {
                    add_path(palette, paths);
                }
            }
        }
    }

    /// The name the item is written under.
    ///
    /// Every item has one, and the names of a document are shared: no two
    /// items in one document have the same name.
    pub fn name(&self) -> &crate::ItemName {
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
}

impl<'text, 'raw> TryFrom<nojson::RawJsonValue<'text, 'raw>> for Item {
    type Error = nojson::JsonParseError;

    fn try_from(value: nojson::RawJsonValue<'text, 'raw>) -> Result<Self, Self::Error> {
        let kind = value
            .to_member("type")?
            .required()?
            .to_unquoted_string_str()?;
        match kind.as_ref() {
            "sprite" => Ok(Self::Sprite(value.try_into()?)),
            "composition" => Ok(Self::Composition(value.try_into()?)),
            "transformation" => Ok(Self::Transformation(value.try_into()?)),
            "tilemap" => Ok(Self::Tilemap(value.try_into()?)),
            "timeline" => Ok(Self::Timeline(value.try_into()?)),
            "alias" => Ok(Self::Alias(value.try_into()?)),
            "palette" => Ok(Self::Palette(value.try_into()?)),
            "tint" => Ok(Self::Tint(value.try_into()?)),
            "rendering" => Ok(Self::Rendering(value.try_into()?)),
            _ => Err(value.invalid(format!("`{kind}` is not an item type"))),
        }
    }
}

impl nojson::DisplayJson for Item {
    fn fmt(&self, f: &mut nojson::JsonFormatter<'_, '_>) -> std::fmt::Result {
        f.object(|f| {
            match self {
                Self::Sprite(sprite) => {
                    f.member("type", "sprite")?;
                    sprite.fmt_members(f)?;
                }
                Self::Composition(composition) => {
                    f.member("type", "composition")?;
                    composition.fmt_members(f)?;
                }
                Self::Transformation(transformation) => {
                    f.member("type", "transformation")?;
                    transformation.fmt_members(f)?;
                }
                Self::Tilemap(tilemap) => {
                    f.member("type", "tilemap")?;
                    tilemap.fmt_members(f)?;
                }
                Self::Timeline(timeline) => {
                    f.member("type", "timeline")?;
                    timeline.fmt_members(f)?;
                }
                Self::Alias(alias) => {
                    f.member("type", "alias")?;
                    alias.fmt_members(f)?;
                }
                Self::Palette(palette) => {
                    f.member("type", "palette")?;
                    palette.fmt_members(f)?;
                }
                Self::Tint(tint) => {
                    f.member("type", "tint")?;
                    tint.fmt_members(f)?;
                }
                Self::Rendering(rendering) => {
                    f.member("type", "rendering")?;
                    rendering.fmt_members(f)?;
                }
            }
            Ok(())
        })
    }
}
