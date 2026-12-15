//! A sprite: a grid of ink and blank cells.

use std::collections::BTreeSet;

use crate::ClassName;
use crate::ItemName;
use crate::Rgba;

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
    fn fmt(&self, f: &mut nojson::JsonFormatter<'_, '_>) -> std::fmt::Result {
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
    fn fmt(&self, f: &mut nojson::JsonFormatter<'_, '_>) -> std::fmt::Result {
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
        crate::Size {
            width: self.0.first().map_or(0, |line| line.len() as u32),
            height: self.0.len() as u32,
        }
    }
}

impl<'text, 'raw> TryFrom<nojson::RawJsonValue<'text, 'raw>> for SpritePixels {
    type Error = nojson::JsonParseError;

    fn try_from(value: nojson::RawJsonValue<'text, 'raw>) -> Result<Self, Self::Error> {
        let mut lines = Vec::new();
        let mut width = None;
        for line in value.to_array()? {
            let parsed = SpriteLine::try_from(line)?;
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
        }
        let pixels = Self::new(lines).expect("every row was checked against the first");
        Ok(pixels)
    }
}

impl nojson::DisplayJson for SpritePixels {
    fn fmt(&self, f: &mut nojson::JsonFormatter<'_, '_>) -> std::fmt::Result {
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

/// The smallest unit of drawing: a grid of cells.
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
    /// The size of the sprite: the size of its grid.
    ///
    /// A sprite has no size beyond its cells, so this is
    /// [`SpritePixels::size`] of [`pixels`](Sprite::pixels).
    pub fn size(&self) -> crate::Size {
        self.pixels.size()
    }

    /// Draws the sprite into a frame of its own size.
    ///
    /// Every cell is painted: an ink cell with [`Colors::ink`] and a blank
    /// cell with [`Colors::blank`].
    pub fn to_frame(&self, colors: Colors) -> crate::Frame {
        let size = self.size();
        let mut frame = crate::Frame::new(size);
        let stride = size.width as usize;
        for (y, line) in self.pixels.lines().iter().enumerate() {
            for (x, pixel) in line.pixels().iter().enumerate() {
                frame.pixels[y * stride + x] = match pixel {
                    SpritePixel::Ink => colors.ink,
                    SpritePixel::Blank => colors.blank,
                };
            }
        }
        frame
    }
}

impl<'text, 'raw> TryFrom<nojson::RawJsonValue<'text, 'raw>> for Sprite {
    type Error = nojson::JsonParseError;

    fn try_from(value: nojson::RawJsonValue<'text, 'raw>) -> Result<Self, Self::Error> {
        crate::check_members(value, &["type", "name", "classes", "pixels"])?;
        let name = value.to_member("name")?.required()?.try_into()?;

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
}


impl Sprite {
    /// Writes the sprite's members into `f`.
    pub fn fmt_members(&self, f: &mut nojson::JsonObjectFormatter<'_, '_, '_>) -> std::fmt::Result {
        f.member("name", &self.name)?;

        if !self.classes.is_empty() {
            f.member("classes", &self.classes)?;
        }
        f.member("pixels", &self.pixels)?;
        Ok(())
    }
}

impl nojson::DisplayJson for Sprite {
    fn fmt(&self, f: &mut nojson::JsonFormatter<'_, '_>) -> std::fmt::Result {
        f.object(|f| self.fmt_members(f))
    }
}
