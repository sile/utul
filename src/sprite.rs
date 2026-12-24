//! A sprite: a grid of ink and blank cells.

use alloc::format;

use alloc::collections::BTreeSet;
use alloc::string::String;
use alloc::vec::Vec;

use crate::ClassName;
use crate::DocumentPath;
use crate::ItemName;
use crate::Rgba;

/// One sprite of a document, with its name carrying the document it is
/// written in.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sprite {
    /// The name the sprite is defined under.
    pub name: ItemName,
    /// The classes the sprite carries. The order carries no meaning.
    pub classes: BTreeSet<ClassName>,
    /// The sprite's rows.
    pub pixels: SpritePixels,
}

impl Sprite {
    /// Reads a sprite written in the document at `path`.
    pub(crate) fn from_json_value(
        path: &DocumentPath,
        value: nojson::RawJsonValue<'_, '_>,
    ) -> Result<Self, nojson::JsonParseError> {
        crate::check_members(value, &["type", "name", "classes", "pixels"])?;
        let name = ItemName::from_json_member(path, value)?;
        let classes: BTreeSet<ClassName> = match value.to_member("classes")?.optional() {
            Some(member) => member.try_into()?,
            None => BTreeSet::new(),
        };
        let pixels = value.to_member("pixels")?.required()?.try_into()?;
        Ok(Self {
            name,
            classes,
            pixels,
        })
    }

    /// Writes the sprite's members as they are written.
    pub(crate) fn fmt_json_members(
        &self,
        f: &mut nojson::JsonObjectFormatter<'_, '_, '_>,
    ) -> core::fmt::Result {
        self.name.fmt_json_member(f)?;
        if !self.classes.is_empty() {
            f.member(
                "classes",
                nojson::json(|f| {
                    f.set_indent_size(0);
                    f.value(&self.classes)
                }),
            )?;
        }
        f.member("pixels", &self.pixels)?;
        Ok(())
    }

    /// The size of the sprite: the size of its grid.
    pub fn size(&self) -> crate::Size {
        self.pixels.size()
    }

    /// The two colors the sprite's cells are painted with under `palettes`.
    ///
    /// The rules of `palettes` are applied top to bottom, each painting the
    /// sprites it matches, and a rule sets only the parts it holds: an `ink`
    /// alone leaves `blank` as the rules before it left it, and the other way
    /// round. A sprite no rule matches keeps the colors a painting starts
    /// from, [`Colors::default`].
    ///
    /// `tints` are the tints the sprite sits inside: every rule's `tint` is
    /// resolved through `library` before it is compared, so `red`,
    /// `red@shared.json` and an alias of `red` match the same tint. A rule
    /// with no `tint` or `class` matches every sprite; a rule with both
    /// matches only a sprite inside that tint and carrying that class.
    ///
    /// Every reference is taken to have been checked by `library`:
    /// `Document::check` refuses a palette whose `tint` is not a tint, so a
    /// `tint` a rule names resolves here.
    pub fn decide_colors(
        &self,
        library: &crate::Library,
        palettes: &[&crate::Palette],
        tints: &[&ItemName],
    ) -> Colors {
        let mut colors = Colors::default();
        for palette in palettes {
            for rule in &palette.colors {
                if rule.matches(library, self, tints) {
                    colors = rule.paint(colors);
                }
            }
        }
        colors
    }
}

/// Draws the sprite into a frame of its own size.
///
/// Every cell is painted: an ink cell with [`Colors::ink`] and a blank
/// cell with [`Colors::blank`].
impl Sprite {
    /// Draws the sprite into a frame of its own size, with the colors
    /// `decide_colors` picks under the context's palettes and tints.
    ///
    /// This is the sprite's part of drawing an item: it is what
    /// `Item::draw` calls for a sprite.
    pub(crate) fn draw(&self, ctx: &crate::item::DrawContext) -> crate::Frame {
        let colors = self.decide_colors(ctx.library(), ctx.palettes(), ctx.tints());
        self.to_frame(colors)
    }

    /// Paints the sprite into a frame of its own size, using `colors`.
    pub fn to_frame(&self, colors: Colors) -> crate::Frame {
        let size = self.size();
        let mut frame = crate::Frame::new(size);
        let stride = size.width() as usize;
        for (y, line) in self.pixels.lines().iter().enumerate() {
            for (x, pixel) in line.pixels().iter().enumerate() {
                frame.pixels[y * stride + x] = match pixel {
                    crate::SpritePixel::Ink => colors.ink,
                    crate::SpritePixel::Blank => colors.blank,
                };
            }
        }
        frame
    }
}

/// One cell of a sprite.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SpritePixel {
    /// `⬛`; a palette gives it its color.
    Ink,
    /// `⬜`; the palette decides its color and whether it shows at all.
    Blank,
}

impl<'text, 'raw> TryFrom<nojson::RawJsonValue<'text, 'raw>> for SpritePixel {
    type Error = nojson::JsonParseError;

    fn try_from(value: nojson::RawJsonValue<'text, 'raw>) -> Result<Self, Self::Error> {
        match value.to_unquoted_string_str()?.as_ref() {
            "⬛" => Ok(Self::Ink),
            "⬜" => Ok(Self::Blank),
            _ => Err(value.invalid("a cell is `⬛` or `⬜`")),
        }
    }
}

impl nojson::DisplayJson for SpritePixel {
    fn fmt(&self, f: &mut nojson::JsonFormatter<'_, '_>) -> core::fmt::Result {
        f.value(match self {
            Self::Ink => "⬛",
            Self::Blank => "⬜",
        })
    }
}

/// One row of a sprite.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SpriteLine(Vec<SpritePixel>);

impl SpriteLine {
    /// Makes a row from `pixels`, left to right.
    pub fn new(pixels: Vec<SpritePixel>) -> Self {
        Self(pixels)
    }

    /// The cells of the row, left to right.
    pub fn pixels(&self) -> &[SpritePixel] {
        &self.0
    }

    /// How many cells the row has.
    pub fn len(&self) -> usize {
        self.0.len()
    }

    /// Whether the row has no cells.
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
}

impl<'text, 'raw> TryFrom<nojson::RawJsonValue<'text, 'raw>> for SpriteLine {
    type Error = nojson::JsonParseError;

    fn try_from(value: nojson::RawJsonValue<'text, 'raw>) -> Result<Self, Self::Error> {
        let text = value.to_unquoted_string_str()?;
        let mut pixels = Vec::new();
        for c in text.chars() {
            let pixel = match c {
                '⬛' => SpritePixel::Ink,
                '⬜' => SpritePixel::Blank,
                _ => return Err(value.invalid(format!("`{c}` is not a cell"))),
            };
            pixels.push(pixel);
        }
        Ok(Self::new(pixels))
    }
}

impl nojson::DisplayJson for SpriteLine {
    fn fmt(&self, f: &mut nojson::JsonFormatter<'_, '_>) -> core::fmt::Result {
        let mut text = String::with_capacity(self.0.len());
        for pixel in &self.0 {
            text.push(match pixel {
                SpritePixel::Ink => '⬛',
                SpritePixel::Blank => '⬜',
            });
        }
        f.value(text)
    }
}

/// The rows of a sprite, top to bottom.
///
/// Every row has the same length. An empty grid is a sprite 0 wide and 0
/// tall.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SpritePixels(Vec<SpriteLine>);

impl SpritePixels {
    /// Makes a grid from `lines`, top to bottom, or returns `None` if the
    /// rows differ in length.
    pub fn new(lines: Vec<SpriteLine>) -> Option<Self> {
        let mut width = None;
        for line in &lines {
            match width {
                None => width = Some(line.len()),
                Some(width) if width != line.len() => return None,
                Some(_) => {}
            }
        }
        Some(Self(lines))
    }

    /// The rows, top to bottom.
    pub fn lines(&self) -> &[SpriteLine] {
        &self.0
    }

    /// Whether the grid has no rows.
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// The size of the grid: the length of its rows across, and how many
    /// rows it has down.
    pub fn size(&self) -> crate::Size {
        let width = self.0.first().map_or(0, |line| line.len() as u32);
        crate::Size::new(width, self.0.len() as u32)
    }
}

impl<'text, 'raw> TryFrom<nojson::RawJsonValue<'text, 'raw>> for SpritePixels {
    type Error = nojson::JsonParseError;

    fn try_from(value: nojson::RawJsonValue<'text, 'raw>) -> Result<Self, Self::Error> {
        let mut lines = Vec::new();
        let mut width = None;
        for line in value.to_array()? {
            let parsed = SpriteLine::try_from(line)?;
            if parsed.len() > crate::Size::MAX as usize {
                return Err(line.invalid(format!(
                    "a row is at most {} cells across",
                    crate::Size::MAX
                )));
            }
            match width {
                None => width = Some(parsed.len()),
                Some(width) if width != parsed.len() => {
                    return Err(line.invalid(format!(
                        "this row has {} cells, but the first row has {width}",
                        parsed.len()
                    )));
                }
                Some(_) => {}
            }
            lines.push(parsed);
            if lines.len() > crate::Size::MAX as usize {
                return Err(value.invalid(format!(
                    "a sprite is at most {} rows down",
                    crate::Size::MAX
                )));
            }
        }
        let pixels = Self::new(lines).expect("every row was checked against the first");
        Ok(pixels)
    }
}

impl nojson::DisplayJson for SpritePixels {
    fn fmt(&self, f: &mut nojson::JsonFormatter<'_, '_>) -> core::fmt::Result {
        f.value(&self.0)
    }
}

/// The two colors a sprite's two kinds of cell are painted with.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Colors {
    /// The color an ink cell takes.
    pub ink: Rgba,
    /// The color a blank cell takes.
    pub blank: Rgba,
}

impl Default for Colors {
    /// The colors a painting starts from: black ink and a fully transparent
    /// blank, the same as a palette element that sets neither.
    fn default() -> Self {
        Self {
            ink: Rgba::BLACK,
            blank: Rgba::TRANSPARENT,
        }
    }
}
