//! One item of a document.

use alloc::{format, vec, vec::Vec};

use crate::{
    Alias, Composition, DocumentPath, Effect, ItemName, ItemRef, Palette, Rendering, Sprite,
    Tilemap, Timeline, Tint,
};

/// What a drawing walks with: the library references resolve in, the
/// palettes in painting order, the tints the current item sits inside, and
/// the turn to draw.
///
/// Drawing is not passed four things everywhere: an item takes the
/// context and hands it down to what it holds, and a `tint` pushes its own
/// name for as long as it draws what it holds.
pub(crate) struct DrawContext<'a> {
    library: &'a crate::Library,
    palettes: &'a [&'a Palette],
    /// The tints the current item sits inside, outermost first. Pushed and
    /// popped by the `tint` that owns them, so a sibling is not tinted by a
    /// tint that is not its parent.
    tints: Vec<&'a ItemName>,
    tick: crate::Ticks,
}

impl<'a> DrawContext<'a> {
    /// The context for drawing a picture outside any tint, with `palettes`
    /// in painting order.
    pub(crate) fn new(
        library: &'a crate::Library,
        tick: crate::Ticks,
        palettes: &'a [&'a Palette],
    ) -> Self {
        Self {
            library,
            palettes,
            tints: Vec::new(),
            tick,
        }
    }

    /// The library references are resolved in.
    pub(crate) fn library(&self) -> &'a crate::Library {
        self.library
    }

    /// The palettes the drawing is made with, in painting order.
    pub(crate) fn palettes(&self) -> &[&'a Palette] {
        self.palettes
    }

    /// The resolved names of the tints the current item sits inside,
    /// outermost first.
    pub(crate) fn tints(&self) -> &[&'a ItemName] {
        &self.tints
    }

    /// The turn to draw, within the picture's length.
    pub(crate) fn tick(&self) -> crate::Ticks {
        self.tick
    }

    /// Runs `draw` with `tint` added to the tints, and takes it off again.
    pub(crate) fn with_tint<F>(&mut self, tint: &'a ItemName, draw: F) -> Option<crate::Frame>
    where
        F: FnOnce(&mut Self) -> Option<crate::Frame>,
    {
        self.tints.push(tint);
        let frame = draw(self);
        self.tints.pop();
        frame
    }

    /// Runs `draw` with the turn drawn set to `tick`, and puts the old one
    /// back afterwards.
    pub(crate) fn with_tick<R, F>(&mut self, tick: crate::Ticks, draw: F) -> R
    where
        F: FnOnce(&mut Self) -> R,
    {
        let old = core::mem::replace(&mut self.tick, tick);
        let result = draw(self);
        self.tick = old;
        result
    }
}

/// One item of a document, whichever kind it is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Item {
    /// `sprite`: a grid of ink and blank cells.
    Sprite(Sprite),
    /// `composition`: several pictures placed on one canvas.
    Composition(Composition),
    /// `effect`: a picture derived from another by operations.
    Effect(Effect),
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

/// The kind of an item, without the item.
///
/// The kind is what a reference is checked against: a reference that may
/// point at a picture names kinds that are pictures, and one that may point
/// at anything names every kind.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ItemKind {
    /// `sprite`.
    Sprite,
    /// `composition`.
    Composition,
    /// `effect`.
    Effect,
    /// `tilemap`.
    Tilemap,
    /// `timeline`.
    Timeline,
    /// `alias`.
    Alias,
    /// `palette`.
    Palette,
    /// `tint`.
    Tint,
    /// `rendering`.
    Rendering,
}

impl core::fmt::Display for ItemKind {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str(match self {
            Self::Sprite => "sprite",
            Self::Composition => "composition",
            Self::Effect => "effect",
            Self::Tilemap => "tilemap",
            Self::Timeline => "timeline",
            Self::Alias => "alias",
            Self::Palette => "palette",
            Self::Tint => "tint",
            Self::Rendering => "rendering",
        })
    }
}

/// What kind of item a reference may point at.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ReferentKind {
    /// A picture: a `sprite`, `composition`, `effect`, `tilemap`,
    /// `timeline`, or `tint`.
    Picture,
    /// A `palette`.
    Palette,
    /// A `tint`.
    Tint,
    /// Any item at all.
    Any,
}

impl ReferentKind {
    /// Whether an item of `kind` may be named by a reference of this kind.
    pub fn allows_kind(&self, kind: ItemKind) -> bool {
        match self {
            Self::Picture => matches!(
                kind,
                ItemKind::Sprite
                    | ItemKind::Composition
                    | ItemKind::Effect
                    | ItemKind::Tilemap
                    | ItemKind::Timeline
                    | ItemKind::Tint
            ),
            Self::Palette => kind == ItemKind::Palette,
            Self::Tint => kind == ItemKind::Tint,
            Self::Any => true,
        }
    }
}

impl core::fmt::Display for ReferentKind {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str(match self {
            Self::Picture => "a picture",
            Self::Palette => "a palette",
            Self::Tint => "a tint",
            Self::Any => "an item",
        })
    }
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
            Self::Effect(effect) => vec![(&effect.item, ReferentKind::Picture)],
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

    /// Draws the item into a frame of its own size, at `ctx.tick()`.
    ///
    /// A picture whose length is 0 draws nothing and gives back `None`:
    /// a placement that gets `None` leaves the canvas as it was. A tick
    /// inside `0..duration` gives `Some` for every other picture; a
    /// picture of length 0 has no tick inside it, so which `tick` it is
    /// handed does not matter.
    ///
    /// Every reference the item makes is taken to have been checked by
    /// `ctx.library()`: the library only holds documents that held when they
    /// were taken, so each one resolves here.
    pub(crate) fn draw<'a>(&'a self, ctx: &mut DrawContext<'a>) -> Option<crate::Frame> {
        match self {
            Self::Sprite(sprite) => Some(sprite.draw(ctx)),
            Self::Composition(composition) => Some(composition.draw(ctx)),
            Self::Tint(tint) => {
                // The tint adds its own name before it draws what it holds.
                // The name is the tint's, not the reference's: a reference
                // through an alias resolves to the tint itself, which is
                // what a palette rule's `tint` is compared against.
                let inside = ctx
                    .library()
                    .resolve(&tint.item)
                    .expect("reference was checked");
                ctx.with_tint(&tint.name, |ctx| inside.draw(ctx))
            }
            // A timeline whose frames' `duration`s add up to 0 draws
            // nothing and is skipped like any other length-0 picture.
            Self::Timeline(timeline) => {
                if crate::Document::measure_item(self, ctx.library())
                    .expect("the length was checked when the document was taken")
                    .expect("a timeline has a length")
                    .duration
                    .get()
                    == 0
                {
                    return None;
                }
                timeline.draw(ctx)
            }
            Self::Effect(effect) => effect.draw(ctx),
            Self::Tilemap(tilemap) => Some(tilemap.draw(ctx)),
            // An `alias` is followed before `draw` is reached: the library
            // resolves a reference to the item at the end of the chain.
            Self::Alias(_) => unreachable!("an alias is resolved before it is drawn"),
            // A `palette` and a `rendering` are not pictures and are never
            // placed as one: the check refuses a reference that names one.
            Self::Palette(_) | Self::Rendering(_) => {
                unreachable!("a palette and a rendering are not pictures")
            }
        }
    }

    /// The kind of the item.
    pub fn kind(&self) -> ItemKind {
        match self {
            Self::Sprite(_) => ItemKind::Sprite,
            Self::Composition(_) => ItemKind::Composition,
            Self::Effect(_) => ItemKind::Effect,
            Self::Tilemap(_) => ItemKind::Tilemap,
            Self::Timeline(_) => ItemKind::Timeline,
            Self::Alias(_) => ItemKind::Alias,
            Self::Palette(_) => ItemKind::Palette,
            Self::Tint(_) => ItemKind::Tint,
            Self::Rendering(_) => ItemKind::Rendering,
        }
    }

    /// The item as a `sprite`, or `None` when it is another kind.
    pub fn as_sprite(&self) -> Option<&Sprite> {
        match self {
            Self::Sprite(sprite) => Some(sprite),
            _ => None,
        }
    }

    /// The item as a `composition`, or `None` when it is another kind.
    pub fn as_composition(&self) -> Option<&Composition> {
        match self {
            Self::Composition(composition) => Some(composition),
            _ => None,
        }
    }

    /// The item as an `effect`, or `None` when it is another kind.
    pub fn as_effect(&self) -> Option<&Effect> {
        match self {
            Self::Effect(effect) => Some(effect),
            _ => None,
        }
    }

    /// The item as a `tilemap`, or `None` when it is another kind.
    pub fn as_tilemap(&self) -> Option<&Tilemap> {
        match self {
            Self::Tilemap(tilemap) => Some(tilemap),
            _ => None,
        }
    }

    /// The item as a `timeline`, or `None` when it is another kind.
    pub fn as_timeline(&self) -> Option<&Timeline> {
        match self {
            Self::Timeline(timeline) => Some(timeline),
            _ => None,
        }
    }

    /// The item as an `alias`, or `None` when it is another kind.
    pub fn as_alias(&self) -> Option<&Alias> {
        match self {
            Self::Alias(alias) => Some(alias),
            _ => None,
        }
    }

    /// The item as a `palette`, or `None` when it is another kind.
    pub fn as_palette(&self) -> Option<&Palette> {
        match self {
            Self::Palette(palette) => Some(palette),
            _ => None,
        }
    }

    /// The item as a `tint`, or `None` when it is another kind.
    pub fn as_tint(&self) -> Option<&Tint> {
        match self {
            Self::Tint(tint) => Some(tint),
            _ => None,
        }
    }

    /// The item as a `rendering`, or `None` when it is another kind.
    pub fn as_rendering(&self) -> Option<&Rendering> {
        match self {
            Self::Rendering(rendering) => Some(rendering),
            _ => None,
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
        paths: &mut alloc::collections::BTreeSet<&'a DocumentPath>,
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
            Self::Effect(effect) => &effect.name,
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
            "sprite" => Ok(Self::Sprite(Sprite::from_json_value(path, value)?)),
            "composition" => Ok(Self::Composition(Composition::from_json_value(
                path, value,
            )?)),
            "effect" => Ok(Self::Effect(Effect::from_json_value(path, value)?)),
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
    ) -> core::fmt::Result {
        match self {
            Self::Sprite(sprite) => {
                f.member("type", "sprite")?;
                sprite.fmt_json_members(f)
            }
            Self::Composition(composition) => {
                f.member("type", "composition")?;
                composition.fmt_json_members(path, f)
            }
            Self::Effect(effect) => {
                f.member("type", "effect")?;
                effect.fmt_json_members(path, f)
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
