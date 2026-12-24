//! A composition: several pictures placed on one canvas.

use alloc::vec::Vec;

use crate::Size;
use crate::{DocumentPath, Frame, ItemName, ItemRef, Position};

/// One picture placed on a composition's canvas.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Placement {
    /// The picture placed here.
    pub item: ItemRef,
    /// Where on the canvas the picture starts.
    pub position: Position,
}

impl Placement {
    /// Reads a placement written in the document at `path`.
    pub(crate) fn from_json_value(
        path: &DocumentPath,
        value: nojson::RawJsonValue<'_, '_>,
    ) -> Result<Self, nojson::JsonParseError> {
        crate::check_members(value, &["item", "x", "y"])?;
        let item = ItemRef::from_json_member(path, value, "item")?;
        let position = Position::from_members(value)?;
        Ok(Self { item, position })
    }

    /// Writes the placement as it is written in the document at `path`.
    ///
    /// A placement is a short object, so it is written on one line: the
    /// indent size is set to 0 here.
    pub(crate) fn fmt_json_value(
        &self,
        path: &DocumentPath,
        f: &mut nojson::JsonFormatter<'_, '_>,
    ) -> core::fmt::Result {
        f.set_indent_size(0);
        f.object(|f| {
            self.item.fmt_json_member(path, f, "item")?;
            self.position.fmt_json_members(f)
        })
    }
}

/// Several pictures overlaid in space into one picture.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Composition {
    /// The name the composition is defined under.
    pub name: ItemName,
    /// The size of the canvas, in cells.
    pub size: Size,
    /// The pictures placed on the canvas, back to front. Never omitted,
    /// even when empty.
    pub placements: Vec<Placement>,
}

impl Composition {
    /// Reads a composition written in the document at `path`.
    pub(crate) fn from_json_value(
        path: &DocumentPath,
        value: nojson::RawJsonValue<'_, '_>,
    ) -> Result<Self, nojson::JsonParseError> {
        crate::check_members(value, &["type", "name", "width", "height", "placements"])?;
        let name = ItemName::from_json_member(path, value)?;
        let size = Size::from_members(value)?;
        let placements = value
            .to_member("placements")?
            .required()?
            .to_array()?
            .map(|value| Placement::from_json_value(path, value))
            .collect::<Result<Vec<_>, _>>()?;
        Ok(Self {
            name,
            size,
            placements,
        })
    }

    /// Writes the composition's members as they are written in the
    /// document at `path`.
    pub(crate) fn fmt_json_members(
        &self,
        path: &DocumentPath,
        f: &mut nojson::JsonObjectFormatter<'_, '_, '_>,
    ) -> core::fmt::Result {
        self.name.fmt_json_member(f)?;
        self.size.fmt_members(f)?;
        f.member(
            "placements",
            nojson::json(|f| {
                f.array(|f| {
                    for placement in &self.placements {
                        f.element(nojson::json(|f| placement.fmt_json_value(path, f)))?;
                    }
                    Ok(())
                })
            }),
        )
    }

    /// Draws the composition into a frame of its own size, at `ctx.tick()`.
    ///
    /// The placements are drawn in order, back to front: a later placement
    /// is blended over the ones before it, so a pixel it leaves transparent
    /// shows what is under it.
    ///
    /// A placement that is a picture of length 0 draws nothing and is
    /// skipped. A placement that does draw is drawn into a frame of its own
    /// size, then pasted at its position, clipped to the composition's
    /// canvas and to its own rectangle: a nested composition is clipped to
    /// its own size first.
    ///
    /// A placement is drawn at `tick` of its own length: a picture of
    /// length `n` is drawn at `ctx.tick() % n`, so that a longer picture
    /// whose elements repeat is drawn at the right turn. A composition of
    /// length 0 gives back an empty canvas, which the placement skips.
    pub(crate) fn draw(&self, ctx: &mut crate::item::DrawContext) -> Frame {
        let mut canvas = Frame::new(self.size);
        for placement in &self.placements {
            let placed = ctx
                .library()
                .resolve(&placement.item)
                .expect("the reference was checked");
            let duration = crate::Document::measure_item(placed, ctx.library())
                .expect("the length was checked when the document was taken")
                .expect("a picture placed in a composition has a length")
                .duration;
            if duration.get() == 0 {
                continue;
            }
            let tick = ctx.tick().wrapped_to(duration);
            if let Some(frame) = ctx.with_tick(tick, |ctx| placed.draw(ctx)) {
                canvas.draw_over(&frame, placement.position);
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

    fn library(documents: &[(&str, &str)]) -> Library {
        let mut library = Library::new();
        for (at, items) in documents {
            library
                .add(document(at, items))
                .expect("the document is checked");
        }
        library
    }

    fn name(at: &str, local_name: &str) -> ItemName {
        ItemName::new(path(at), local_name).expect("the test name is a name")
    }

    fn draw_at(
        library: &Library,
        at: &str,
        item: &str,
        tick: u32,
        palettes: &[&Palette],
    ) -> Option<crate::Frame> {
        let item = library
            .resolve(&ItemRef::new(name(at, item)))
            .expect("the item is there");
        let mut ctx = DrawContext::new(library, Ticks::new(tick), palettes);
        item.draw(&mut ctx)
    }

    fn palette<'a>(library: &'a Library, at: &str, local_name: &str) -> &'a Palette {
        match library.get_item(&name(at, local_name)) {
            Some(Item::Palette(palette)) => palette,
            item => panic!("`{local_name}` is not a palette: {item:?}"),
        }
    }

    fn rgba(r: u8, g: u8, b: u8, a: u8) -> Rgba {
        Rgba { r, g, b, a }
    }

    fn pixel(frame: &crate::Frame, x: u32, y: u32) -> Rgba {
        let stride = frame.width as usize;
        frame.pixels[y as usize * stride + x as usize]
    }

    #[test]
    fn a_placement_is_drawn_at_its_position() {
        let library = library(&[(
            "a.json",
            r##"{"type":"sprite","name":"dot","pixels":["⬛⬜"]},
                {"type":"composition","name":"scene","width":4,"height":2,
                 "placements":[{"item":"dot","x":2,"y":1}]}"##,
        )]);

        let frame =
            draw_at(&library, "a.json", "scene", 0, &[]).expect("a composition always draws");

        assert_eq!((frame.width, frame.height), (4, 2));
        assert_eq!(pixel(&frame, 0, 0), Rgba::TRANSPARENT);
        assert_eq!(pixel(&frame, 2, 1), Rgba::BLACK);
        assert_eq!(pixel(&frame, 3, 1), Rgba::TRANSPARENT);
    }

    #[test]
    fn a_later_placement_is_drawn_over_an_earlier_one() {
        let library = library(&[(
            "a.json",
            r##"{"type":"sprite","name":"red-dot","classes":["red"],"pixels":["⬛"]},
                {"type":"sprite","name":"blue-dot","classes":["blue"],"pixels":["⬛"]},
                {"type":"composition","name":"scene","width":1,"height":1,
                 "placements":[{"item":"red-dot"},{"item":"blue-dot"}]},
                {"type":"palette","name":"p","colors":[
                    {"class":"red","ink":"#ff0000"},
                    {"class":"blue","ink":"#0000ff"}
                ]}"##,
        )]);
        let p = palette(&library, "a.json", "p");

        let frame = draw_at(&library, "a.json", "scene", 0, &[p]).unwrap();

        assert_eq!(pixel(&frame, 0, 0), rgba(0, 0, 255, 255));
    }

    #[test]
    fn a_placement_off_the_canvas_is_clipped() {
        let library = library(&[(
            "a.json",
            r##"{"type":"sprite","name":"strip","pixels":["⬛⬛"]},
                {"type":"composition","name":"scene","width":2,"height":1,
                 "placements":[{"item":"strip","x":-1}]}"##,
        )]);

        let frame = draw_at(&library, "a.json", "scene", 0, &[]).unwrap();

        assert_eq!(pixel(&frame, 0, 0), Rgba::BLACK);
        assert_eq!(pixel(&frame, 1, 0), Rgba::TRANSPARENT);
    }

    #[test]
    fn a_placement_of_length_zero_is_skipped() {
        let library = library(&[(
            "a.json",
            r##"{"type":"sprite","name":"dot","pixels":["⬛"]},
                {"type":"timeline","name":"nothing","frames":[]},
                {"type":"composition","name":"scene","width":1,"height":1,
                 "placements":[{"item":"nothing"}]}"##,
        )]);

        let frame = draw_at(&library, "a.json", "scene", 0, &[]).unwrap();

        assert_eq!(pixel(&frame, 0, 0), Rgba::TRANSPARENT);
    }
}
