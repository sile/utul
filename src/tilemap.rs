//! A tilemap: pictures tiled on a grid.

use alloc::{format, vec::Vec};

use crate::{DocumentPath, Frame, ItemName, ItemRef, Position};

/// One tile of a tilemap's grid, as it is drawn: the item it resolved to,
/// its size and its length.
struct PlacedTile<'a> {
    item: &'a crate::Item,
    size: crate::Size,
    duration: crate::Ticks,
}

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
        let width = self.0.first().map_or(0, |line| line.len() as u32);
        crate::Size::new(width, self.0.len() as u32)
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
    ) -> core::fmt::Result {
        self.name.fmt_json_member(f)?;
        f.member(
            "tiles",
            nojson::json(|f| {
                f.array(|f| {
                    for line in self.tiles.lines() {
                        f.element(nojson::json(|f| {
                            f.set_indent_size(0);
                            f.array(|f| {
                                for tile in line.tiles() {
                                    f.element(nojson::json(|f| tile.fmt_json_value(path, f)))?;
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

    /// Draws the tilemap into a frame of its own size, at `ctx.tick()`.
    ///
    /// The tiles are drawn in order, top to bottom and left to right, each
    /// into a frame of its own size and pasted at its cell: the cell
    /// `(column, row)` is at `(column * cell width, row * cell height)`. A
    /// later tile is blended over the ones before it, so a pixel it leaves
    /// transparent shows what is under it. There is no canvas besides the
    /// tiles: an empty tilemap gives back a frame 0 wide and 0 tall.
    ///
    /// A tile that is a picture of length 0 draws nothing and is skipped.
    /// A tile that does draw is drawn at `ctx.tick() % n`, where `n` is the
    /// tile's length, like a placement of a composition.
    ///
    /// The cell size is the size of the first tile, which every tile has:
    /// the check refused a tilemap whose tiles differ in size.
    pub(crate) fn draw(&self, ctx: &mut crate::item::DrawContext) -> Frame {
        // Resolve and measure every tile first: the cell size is the size
        // of the first tile, and the canvas is the cells times it.
        let mut tiles: Vec<Vec<PlacedTile>> = Vec::new();
        for line in self.tiles.lines() {
            let mut row = Vec::new();
            for tile in line.tiles() {
                let placed = ctx
                    .library()
                    .resolve(tile)
                    .expect("the reference was checked");
                let info = crate::Document::measure_item(placed, ctx.library())
                    .expect("the length was checked when the document was taken")
                    .expect("a picture used as a tile has a length");
                row.push(PlacedTile {
                    item: placed,
                    size: info.size,
                    duration: info.duration,
                });
            }
            tiles.push(row);
        }
        let Some(cell) = tiles
            .first()
            .and_then(|row| row.first())
            .map(|tile| tile.size)
        else {
            return Frame::new(crate::Size::new(0, 0));
        };
        let cells = self.tiles.size();
        // The product fits: the document was checked against the limit.
        let mut canvas = Frame::new(crate::Size::new(
            cells.width() * cell.width(),
            cells.height() * cell.height(),
        ));
        for (row, line) in tiles.iter().enumerate() {
            for (column, tile) in line.iter().enumerate() {
                if tile.duration.get() == 0 {
                    continue;
                }
                let tick = ctx.tick().wrapped_to(tile.duration);
                if let Some(frame) = ctx.with_tick(tick, |ctx| tile.item.draw(ctx)) {
                    let position = Position {
                        x: (column as u32 * cell.width()) as i32,
                        y: (row as u32 * cell.height()) as i32,
                    };
                    canvas.draw_over(&frame, position);
                }
            }
        }
        canvas
    }
}

#[cfg(test)]
mod tests {
    use crate::item::DrawContext;
    use crate::{Document, DocumentPath, Item, ItemName, ItemRef, Library, Palette, Rgba, Ticks};
    use alloc::format;

    const HEADER: &str = r#"{"utul":"0.1"}"#;

    fn path(at: &str) -> DocumentPath {
        DocumentPath::new(at).expect("the test path is relative")
    }

    fn document(at: &str, items: &str) -> Document {
        Document::parse(path(at), &format!("[{HEADER},{items}]"))
            .expect("the test document is valid")
    }

    fn library(items: &str) -> Library {
        let mut library = Library::new();
        library
            .add(document("a.json", items))
            .expect("the document is checked");
        library
    }

    fn name(local_name: &str) -> ItemName {
        ItemName::new(path("a.json"), local_name).expect("the test name is a name")
    }

    fn palette<'a>(library: &'a Library, local_name: &str) -> &'a Palette {
        match library.get_item(&name(local_name)) {
            Some(Item::Palette(palette)) => palette,
            item => panic!("`{local_name}` is not a palette: {item:?}"),
        }
    }

    fn draw_at(library: &Library, local_name: &str, tick: u32) -> Option<crate::Frame> {
        let item = library
            .resolve(&ItemRef::new(name(local_name)))
            .expect("the item is there");
        let mut ctx = DrawContext::new(library, Ticks::new(tick), &[]);
        item.draw(&mut ctx)
    }

    fn draw_with_palette(library: &Library, local_name: &str, tick: u32) -> Option<crate::Frame> {
        let p = palette(library, "p");
        let item = library
            .resolve(&ItemRef::new(name(local_name)))
            .expect("the item is there");
        let palettes = [p];
        let mut ctx = DrawContext::new(library, Ticks::new(tick), &palettes);
        item.draw(&mut ctx)
    }

    fn pixel(frame: &crate::Frame, x: u32, y: u32) -> Rgba {
        frame.pixels[y as usize * frame.width as usize + x as usize]
    }

    const RED_BLUE_PALETTE: &str = r##"{"type":"palette","name":"p","colors":[
        {"class":"red","ink":"#ff0000"},{"class":"blue","ink":"#0000ff"}]}"##;

    #[test]
    fn a_tile_is_drawn_at_its_cell() {
        let library = library(&format!(
            r##"{},{},{RED_BLUE_PALETTE},
                {{"type":"tilemap","name":"grid","tiles":[["red","blue"],["blue","red"]]}}"##,
            r##"{"type":"sprite","name":"red","classes":["red"],"pixels":["⬛"]}"##,
            r##"{"type":"sprite","name":"blue","classes":["blue"],"pixels":["⬛"]}"##,
        ));

        let frame = draw_with_palette(&library, "grid", 0).unwrap();

        assert_eq!((frame.width, frame.height), (2, 2));
        let red = Rgba {
            r: 255,
            g: 0,
            b: 0,
            a: 255,
        };
        let blue = Rgba {
            r: 0,
            g: 0,
            b: 255,
            a: 255,
        };
        assert_eq!(pixel(&frame, 0, 0), red);
        assert_eq!(pixel(&frame, 1, 0), blue);
        assert_eq!(pixel(&frame, 0, 1), blue);
        assert_eq!(pixel(&frame, 1, 1), red);
    }

    #[test]
    fn cells_are_placed_by_the_size_of_a_tile() {
        // A tile 2 by 2 makes every cell 2 by 2, and a tilemap of 2 cells
        // across and 1 down is then 4 by 2, not 2 by 1.
        let library = library(
            r##"{"type":"sprite","name":"big","pixels":["⬛⬛","⬛⬛"]},
                {"type":"tilemap","name":"grid","tiles":[["big","big"]]}"##,
        );

        let frame = draw_at(&library, "grid", 0).unwrap();

        assert_eq!((frame.width, frame.height), (4, 2));
    }

    #[test]
    fn an_empty_tilemap_draws_an_empty_frame() {
        let library = library(r#"{"type":"tilemap","name":"none","tiles":[]}"#);

        let frame = draw_at(&library, "none", 0).unwrap();

        assert_eq!((frame.width, frame.height), (0, 0));
        assert!(frame.pixels.is_empty());
    }

    #[test]
    fn a_tile_of_length_zero_is_skipped() {
        let library = library(
            r##"{"type":"sprite","name":"red","classes":["red"],"pixels":["⬛"]},
                {"type":"timeline","name":"nothing","frames":[]},
                {"type":"composition","name":"cell","width":1,"height":1,
                 "placements":[{"item":"nothing"}]},
                {"type":"tilemap","name":"grid","tiles":[["cell"]]}"##,
        );
        // `cell` is a 1 by 1 canvas with a length-0 placement, so the
        // tilemap is 1 by 1 and there is nothing in it.

        let frame = draw_at(&library, "grid", 0).unwrap();

        assert_eq!((frame.width, frame.height), (1, 1));
        assert_eq!(pixel(&frame, 0, 0), Rgba::TRANSPARENT);
    }

    #[test]
    fn a_tile_is_drawn_at_the_tick_wrapped_to_its_length() {
        let library = library(&format!(
            r##"{},{},
                {{"type":"timeline","name":"blink","frames":[
                    {{"item":"red","duration":2}},{{"item":"blue","duration":1}}]}},
                {{"type":"tilemap","name":"grid","tiles":[["blink"]]}},
                {RED_BLUE_PALETTE}"##,
            r##"{"type":"sprite","name":"red","classes":["red"],"pixels":["⬛"]}"##,
            r##"{"type":"sprite","name":"blue","classes":["blue"],"pixels":["⬛"]}"##,
        ));

        // The tilemap has length 3, and tick 3 is tick 0 of `blink`.
        let frame = draw_with_palette(&library, "grid", 3).unwrap();
        assert_eq!(
            pixel(&frame, 0, 0),
            Rgba {
                r: 255,
                g: 0,
                b: 0,
                a: 255
            }
        );
    }
}
