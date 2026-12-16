//! One item of a document.

use crate::ReferentKind;
use crate::tmp::{
    Alias, Composition, DocumentPath, ItemName, ItemRef, Palette, Rendering, SpriteItem, Tilemap,
    Timeline, Tint, Transformation,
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
    /// Every reference this item makes, and what each may point at.
    ///
    /// The references are in the order they are written, and a document
    /// named more than once appears every time: this is what the check of
    /// the whole walks, and it has to see each of them.
    pub(crate) fn references(&self) -> Vec<(&ItemRef, ReferentKind)> {
        match self {
            Self::Sprite(_) => Vec::new(),
            Self::Composition(composition) => composition
                .placements
                .iter()
                .map(|placement| (&placement.item, ReferentKind::Picture))
                .collect(),
            Self::Transformation(transformation) => {
                vec![(&transformation.item, ReferentKind::Picture)]
            }
            Self::Tilemap(tilemap) => tilemap
                .tiles
                .lines()
                .iter()
                .flat_map(|line| line.tiles())
                .map(|tile| (tile, ReferentKind::Picture))
                .collect(),
            Self::Timeline(timeline) => timeline
                .frames
                .iter()
                .map(|frame| (&frame.item, ReferentKind::Picture))
                .collect(),
            Self::Alias(alias) => vec![(&alias.item, ReferentKind::Any)],
            Self::Palette(palette) => palette
                .colors
                .iter()
                .filter_map(|color| color.tint.as_ref())
                .map(|tint| (tint, ReferentKind::Tint))
                .collect(),
            Self::Tint(tint) => vec![(&tint.item, ReferentKind::Picture)],
            Self::Rendering(rendering) => {
                let mut references: Vec<(&ItemRef, ReferentKind)> =
                    vec![(&rendering.item, ReferentKind::Picture)];
                references.extend(
                    rendering
                        .palettes
                        .iter()
                        .map(|palette| (palette, ReferentKind::Palette)),
                );
                references
            }
        }
    }

    /// The kind of the item.
    pub fn kind(&self) -> crate::ItemKind {
        match self {
            Self::Sprite(_) => crate::ItemKind::Sprite,
            Self::Composition(_) => crate::ItemKind::Composition,
            Self::Transformation(_) => crate::ItemKind::Transformation,
            Self::Tilemap(_) => crate::ItemKind::Tilemap,
            Self::Timeline(_) => crate::ItemKind::Timeline,
            Self::Alias(_) => crate::ItemKind::Alias,
            Self::Palette(_) => crate::ItemKind::Palette,
            Self::Tint(_) => crate::ItemKind::Tint,
            Self::Rendering(_) => crate::ItemKind::Rendering,
        }
    }

    /// Adds the paths this item refers to into `paths`.
    ///
    /// Only the documents are collected, once each: a name in this document
    /// is not a path, and an item naming the same document twice adds it
    /// once. An item's own document is not listed either: a reference whose
    /// path is the document's own is a name in this document.
    pub(crate) fn add_paths<'a>(
        &'a self,
        paths: &mut std::collections::BTreeSet<&'a crate::DocumentPath>,
    ) {
        let own = self.name().path();
        for (reference, _) in self.references() {
            if reference.path() != own {
                paths.insert(reference.path());
            }
        }
    }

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
            "composition" => Ok(Self::Composition(Composition::from_json_value(
                path, value,
            )?)),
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
