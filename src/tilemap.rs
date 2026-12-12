//! A tilemap: pictures tiled on a grid.

use crate::ItemName;
use crate::ItemRef;

/// One row of a tilemap's cells.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TileLine(Vec<ItemRef>);

impl TileLine {
    /// Makes a row from `tiles`, left to right.
    pub fn new(tiles: Vec<ItemRef>) -> Self {
        Self(tiles)
    }

    /// The tiles of the row, left to right.
    pub fn tiles(&self) -> &[ItemRef] {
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

impl<'text, 'raw> TryFrom<nojson::RawJsonValue<'text, 'raw>> for TileLine {
    type Error = nojson::JsonParseError;

    fn try_from(value: nojson::RawJsonValue<'text, 'raw>) -> Result<Self, Self::Error> {
        Ok(Self(
            value
                .to_array()?
                .map(ItemRef::try_from)
                .collect::<Result<_, _>>()?,
        ))
    }
}

impl nojson::DisplayJson for TileLine {
    fn fmt(&self, f: &mut nojson::JsonFormatter<'_, '_>) -> std::fmt::Result {
        f.value(&self.0)
    }
}

/// A tilemap's cells, top to bottom.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TileLines(Vec<TileLine>);

impl TileLines {
    /// Makes the cells from `lines`, or returns `None` if the rows differ
    /// in length.
    pub fn new(lines: Vec<TileLine>) -> Option<Self> {
        let width = lines.first().map(TileLine::len);
        if lines.iter().skip(1).any(|line| Some(line.len()) != width) {
            return None;
        }
        Some(Self(lines))
    }

    /// The rows, top to bottom.
    pub fn lines(&self) -> &[TileLine] {
        &self.0
    }

    /// How many cells across, and how many cells down.
    pub fn size(&self) -> crate::Size {
        crate::Size {
            width: self.0.first().map_or(0, |line| line.len() as u32),
            height: self.0.len() as u32,
        }
    }

    /// Whether there is no cell at all.
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
}

impl<'text, 'raw> TryFrom<nojson::RawJsonValue<'text, 'raw>> for TileLines {
    type Error = nojson::JsonParseError;

    fn try_from(value: nojson::RawJsonValue<'text, 'raw>) -> Result<Self, Self::Error> {
        let mut lines = Vec::new();
        let mut width = None;
        for line in value.to_array()? {
            let parsed = TileLine::try_from(line)?;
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
        Ok(Self::new(lines).expect("every row was checked against the first"))
    }
}

impl nojson::DisplayJson for TileLines {
    fn fmt(&self, f: &mut nojson::JsonFormatter<'_, '_>) -> std::fmt::Result {
        f.value(&self.0)
    }
}

/// A picture built by tiling pictures on a grid.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Tilemap {
    /// The name the tilemap is defined under.
    pub name: ItemName,
    /// The tiles, top to bottom. Every tile is the size of a cell.
    pub tiles: TileLines,
}

impl<'text, 'raw> TryFrom<nojson::RawJsonValue<'text, 'raw>> for Tilemap {
    type Error = nojson::JsonParseError;

    fn try_from(value: nojson::RawJsonValue<'text, 'raw>) -> Result<Self, Self::Error> {
        crate::check_members(value, &["type", "name", "tiles"])?;
        Ok(Self {
            name: value.to_member("name")?.required()?.try_into()?,
            tiles: value.to_member("tiles")?.required()?.try_into()?,
        })
    }
}

impl Tilemap {
    /// Writes the tilemap's members into `f`.
    pub fn fmt_members(&self, f: &mut nojson::JsonObjectFormatter<'_, '_, '_>) -> std::fmt::Result {
        f.member("name", &self.name)?;
        f.member("tiles", &self.tiles)?;
        Ok(())
    }
}

impl nojson::DisplayJson for Tilemap {
    fn fmt(&self, f: &mut nojson::JsonFormatter<'_, '_>) -> std::fmt::Result {
        f.object(|f| self.fmt_members(f))
    }
}
