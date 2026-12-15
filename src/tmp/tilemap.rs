//! A tilemap: pictures tiled on a grid.

use crate::tmp::{DocumentPath, ItemName, ItemRef};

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

/// A picture built by tiling pictures on a grid.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Tilemap {
    /// The name the tilemap is defined under.
    pub name: ItemName,
    /// The tiles, top to bottom. Every tile is the size of a cell.
    pub tiles: TileLines,
}

impl Tilemap {
    /// Reads a tilemap written in the document at `path`.
    pub(crate) fn from_json_value(
        path: &DocumentPath,
        value: nojson::RawJsonValue<'_, '_>,
    ) -> Result<Self, nojson::JsonParseError> {
        crate::check_members(value, &["type", "name", "tiles"])?;
        let name = ItemName::from_json_member(path, value)?;
        let mut lines = Vec::new();
        let mut width: Option<usize> = None;
        for line in value.to_member("tiles")?.required()?.to_array()? {
            let mut tiles = Vec::new();
            for cell in line.to_array()? {
                tiles.push(ItemRef::from_json_value(path, cell)?);
            }
            match width {
                None => width = Some(tiles.len()),
                Some(width) if width != tiles.len() => {
                    return Err(line.invalid(format!(
                        "this row has {} cells, but the first row has {width}",
                        tiles.len()
                    )));
                }
                Some(_) => {}
            }
            lines.push(TileLine::new(tiles));
        }
        let tiles = TileLines::new(lines).expect("every row was checked against the first");
        Ok(Self { name, tiles })
    }

    /// Writes the tilemap's members as they are written in the document at
    /// `path`.
    pub(crate) fn fmt_json_members(
        &self,
        path: &DocumentPath,
        f: &mut nojson::JsonObjectFormatter<'_, '_, '_>,
    ) -> std::fmt::Result {
        self.name.fmt_json_member(f)?;
        f.member(
            "tiles",
            nojson::json(|f| {
                f.array(|f| {
                    for line in self.tiles.lines() {
                        f.element(nojson::json(|f| {
                            f.array(|f| {
                                for tile in line.tiles() {
                                    f.element(nojson::json(|f| {
                                        tile.fmt_json_value(f, path)
                                    }))?;
                                }
                                Ok(())
                            })
                        }))?;
                    }
                    Ok(())
                })
            }),
        )
    }
}
