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

/// What a reference may point at.
///
/// The specification says of each member that it names a picture or a
/// `palette`; this is that word as a value, so that a reference and what it
/// may point at are written together.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReferentKind {
    /// Anything drawn: a `sprite`, `composition`, `transformation`, `tilemap`,
    /// `timeline`, `tint`, or an alias of one. A `rendering` is not a
    /// picture and is never one of these.
    Picture,
    /// A `palette`, or an alias of one.
    Palette,
    /// A `tint`, or an alias of one.
    Tint,
    /// Any item at all: what an `alias` may stand for. An alias may point at
    /// a `rendering` too, though a `rendering` is still not a picture, so
    /// placing one is refused where it is placed.
    Any,
}

impl ReferentKind {
    /// Whether an item of this kind is one this may point at.
    pub(crate) fn allows(self, item: &Item) -> bool {
        self.allows_kind(item.kind())
    }

    /// Whether an item of `kind` is one this may point at.
    pub(crate) fn allows_kind(self, kind: ItemKind) -> bool {
        match self {
            Self::Picture => !matches!(kind, ItemKind::Rendering | ItemKind::Palette),
            Self::Palette => matches!(kind, ItemKind::Palette),
            Self::Tint => matches!(kind, ItemKind::Tint),
            Self::Any => true,
        }
    }
}

impl std::fmt::Display for ReferentKind {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let name = match self {
            Self::Picture => "a picture",
            Self::Palette => "a palette",
            Self::Tint => "a tint",
            Self::Any => "an item",
        };
        f.write_str(name)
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

/// The kind of an item, without the item itself.
///
/// A `type` string of a document as a value, so that an error can say what
/// an item is when its reference was expected to point at something else.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ItemKind {
    /// `sprite`
    Sprite,
    /// `composition`
    Composition,
    /// `transformation`
    Transformation,
    /// `tilemap`
    Tilemap,
    /// `timeline`
    Timeline,
    /// `alias`
    Alias,
    /// `palette`
    Palette,
    /// `tint`
    Tint,
    /// `rendering`
    Rendering,
}

impl std::fmt::Display for ItemKind {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let name = match self {
            Self::Sprite => "sprite",
            Self::Composition => "composition",
            Self::Transformation => "transformation",
            Self::Tilemap => "tilemap",
            Self::Timeline => "timeline",
            Self::Alias => "alias",
            Self::Palette => "palette",
            Self::Tint => "tint",
            Self::Rendering => "rendering",
        };
        f.write_str(name)
    }
}

impl Item {
    /// The kind of the item.
    pub fn kind(&self) -> ItemKind {
        match self {
            Self::Sprite(_) => ItemKind::Sprite,
            Self::Composition(_) => ItemKind::Composition,
            Self::Transformation(_) => ItemKind::Transformation,
            Self::Tilemap(_) => ItemKind::Tilemap,
            Self::Timeline(_) => ItemKind::Timeline,
            Self::Alias(_) => ItemKind::Alias,
            Self::Palette(_) => ItemKind::Palette,
            Self::Tint(_) => ItemKind::Tint,
            Self::Rendering(_) => ItemKind::Rendering,
        }
    }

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
            Self::Palette(palette) => palette.add_paths(paths),
            Self::Tint(tint) => add_path(&tint.item, paths),
            Self::Rendering(rendering) => {
                add_path(&rendering.item, paths);
                for palette in &rendering.palettes {
                    add_path(palette, paths);
                }
            }
        }
    }

    /// Every reference this item makes, and what each may point at.
    ///
    /// The references are in the order they are written, and a document
    /// named more than once appears every time: this is what the check of
    /// the whole walks, and it has to see each of them.
    pub(crate) fn references(&self) -> Vec<(&crate::ItemRef, ReferentKind)> {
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
            Self::Palette(palette) => palette.references(),
            Self::Tint(tint) => vec![(&tint.item, ReferentKind::Picture)],
            Self::Rendering(rendering) => {
                let mut references: Vec<(&crate::ItemRef, ReferentKind)> =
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
