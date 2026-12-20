//! A transformation: a picture derived from another by a sequence of
//! operations.

use crate::Size;
use crate::{DocumentPath, Frame, ItemName, ItemRef, Position};

/// One operation a transformation applies.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Op {
    /// `clip`: keeps a rectangle of the picture, padding it where the
    /// rectangle lies outside.
    Clip(Clip),
}

impl Op {
    /// Reads an operation written in the document at `path`.
    pub(crate) fn from_json_value(
        path: &DocumentPath,
        value: nojson::RawJsonValue<'_, '_>,
    ) -> Result<Self, nojson::JsonParseError> {
        let op = value
            .to_member("op")?
            .required()?
            .to_unquoted_string_str()?;
        match op.as_ref() {
            "clip" => {
                crate::check_members(value, &["op", "x", "y", "width", "height"])?;
                Ok(Self::Clip(Clip::from_json_value(path, value)?))
            }
            _ => Err(value.invalid(format!("`{op}` is not an operation"))),
        }
    }

    /// Writes the operation as it is written in the document at `path`.
    pub(crate) fn fmt_json_value(
        &self,
        path: &DocumentPath,
        f: &mut nojson::JsonFormatter<'_, '_>,
    ) -> std::fmt::Result {
        match self {
            Self::Clip(clip) => clip.fmt_json_value(path, f),
        }
    }
}

/// Keeps a rectangle of the picture, with the picture's top-left corner at
/// `(0, 0)`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Clip {
    /// Where the rectangle starts, with the picture's top-left corner at
    /// `(0, 0)`.
    pub position: Position,
    /// The size of the rectangle.
    pub size: Size,
}

impl Clip {
    /// Reads a clip written in the document at `path`.
    pub(crate) fn from_json_value(
        _path: &DocumentPath,
        value: nojson::RawJsonValue<'_, '_>,
    ) -> Result<Self, nojson::JsonParseError> {
        Ok(Self {
            position: Position::from_members(value)?,
            size: Size::from_members(value)?,
        })
    }

    /// Writes the clip as it is written in the document at `path`.
    pub(crate) fn fmt_json_value(
        &self,
        _path: &DocumentPath,
        f: &mut nojson::JsonFormatter<'_, '_>,
    ) -> std::fmt::Result {
        f.object(|f| {
            f.member("op", "clip")?;
            self.position.fmt_json_members(f)?;
            self.size.fmt_members(f)?;
            Ok(())
        })
    }

    /// Keeps the rectangle of `frame`, a new frame of the clip's size.
    ///
    /// The rectangle's top-left corner is at `position` of `frame`, with
    /// the frame's top-left corner at `(0, 0)`. A pixel of the rectangle
    /// that lies outside `frame` is blank: nothing is drawn there, and it
    /// stays [`Rgba::TRANSPARENT`](crate::Rgba::TRANSPARENT) whatever colours
    /// the palette paints. The arithmetic is done in `i64` so that a
    /// position far outside the frame does not overflow.
    fn apply(&self, frame: &Frame) -> Frame {
        let mut kept = Frame::new(self.size);
        let (cw, ch) = (kept.width as i64, kept.height as i64);
        let (fw, fh) = (frame.width as i64, frame.height as i64);
        let (x, y) = (self.position.x as i64, self.position.y as i64);
        // The part of the rectangle that lies on the frame, in the
        // rectangle's own columns and rows. A part with no column or row
        // (right <= left or bottom <= top) is a range nothing runs over.
        let left = (-x).max(0).min(cw);
        let right = (fw - x).max(0).min(cw);
        let top = (-y).max(0).min(ch);
        let bottom = (fh - y).max(0).min(ch);
        for cy in top..bottom {
            for cx in left..right {
                let at = cy as usize * kept.width as usize + cx as usize;
                let from = (y + cy) as usize * frame.width as usize + (x + cx) as usize;
                kept.pixels[at] = frame.pixels[from];
            }
        }
        kept
    }
}

/// A picture derived from another by a sequence of operations.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Transformation {
    /// The name the transformation is defined under.
    pub name: ItemName,
    /// The picture the operations are applied to.
    pub item: ItemRef,
    /// The operations, applied in order.
    pub ops: Vec<Op>,
}

impl Transformation {
    /// Reads a transformation written in the document at `path`.
    pub(crate) fn from_json_value(
        path: &DocumentPath,
        value: nojson::RawJsonValue<'_, '_>,
    ) -> Result<Self, nojson::JsonParseError> {
        crate::check_members(value, &["type", "name", "item", "ops"])?;
        Ok(Self {
            name: ItemName::from_json_member(path, value)?,
            item: ItemRef::from_json_member(path, value, "item")?,
            ops: value
                .to_member("ops")?
                .required()?
                .to_array()?
                .map(|value| Op::from_json_value(path, value))
                .collect::<Result<Vec<_>, _>>()?,
        })
    }

    /// Writes the transformation's members as they are written in the
    /// document at `path`.
    pub(crate) fn fmt_json_members(
        &self,
        path: &DocumentPath,
        f: &mut nojson::JsonObjectFormatter<'_, '_, '_>,
    ) -> std::fmt::Result {
        self.name.fmt_json_member(f)?;
        self.item.fmt_json_member(path, f, "item")?;
        f.member(
            "ops",
            nojson::json(|f| {
                f.array(|f| {
                    for op in &self.ops {
                        f.element(nojson::json(|f| op.fmt_json_value(path, f)))?;
                    }
                    Ok(())
                })
            }),
        )
    }

    /// Draws the picture the transformation holds at `ctx.tick()`, with the
    /// operations applied in order.
    ///
    /// The picture is drawn first, into a frame of its own size, and each
    /// operation makes a new frame from the one before it. `ops` may be
    /// empty: the picture is drawn unchanged. The turn is the one the item
    /// is drawn at: no operation moves it.
    ///
    /// A picture of length 0 draws nothing and gives back `None`, and so
    /// does a transformation of one: there is no tick inside it to draw.
    pub(crate) fn draw(&self, ctx: &mut crate::item::DrawContext) -> Option<Frame> {
        let inside = ctx
            .library()
            .resolve(&self.item)
            .expect("the reference was checked");
        let duration = crate::Document::measure_item(inside, ctx.library())
            .expect("the length was checked when the document was taken")
            .expect("a picture a transformation holds has a length")
            .duration;
        if duration.get() == 0 {
            return None;
        }
        let tick = crate::Ticks::new(ctx.tick().get() % duration.get());
        let mut frame = ctx.with_tick(tick, |ctx| inside.draw(ctx))?;
        for op in &self.ops {
            match op {
                Op::Clip(clip) => frame = clip.apply(&frame),
            }
        }
        Some(frame)
    }
}

#[cfg(test)]
mod tests {
    use crate::item::DrawContext;
    use crate::{Document, DocumentPath, Item, ItemName, ItemRef, Library, Rgba, Ticks};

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

    fn draw_at(library: &Library, local_name: &str, tick: u32) -> Option<crate::Frame> {
        let item = library
            .resolve(&ItemRef::new(name(local_name)))
            .expect("the item is there");
        let mut ctx = DrawContext::new(library, Ticks::new(tick), &[]);
        item.draw(&mut ctx)
    }

    fn pixel(frame: &crate::Frame, x: u32, y: u32) -> Rgba {
        frame.pixels[y as usize * frame.width as usize + x as usize]
    }

    fn strip() -> String {
        r#"{"type":"sprite","name":"strip","pixels":["⬛⬜⬛"]}"#.to_string()
    }

    #[test]
    fn a_transformation_with_no_ops_draws_its_picture() {
        let library = library(&format!(
            r#"{},{}"#,
            strip(),
            r#"{"type":"transformation","name":"same","item":"strip","ops":[]}"#
        ));

        let frame = draw_at(&library, "same", 0).expect("a transformation draws");

        assert_eq!((frame.width, frame.height), (3, 1));
        assert_eq!(pixel(&frame, 0, 0), Rgba::BLACK);
        assert_eq!(pixel(&frame, 1, 0), Rgba::TRANSPARENT);
        assert_eq!(pixel(&frame, 2, 0), Rgba::BLACK);
    }

    #[test]
    fn a_clip_keeps_its_rectangle_of_the_picture() {
        let library = library(&format!(
            r#"{},{}"#,
            strip(),
            r#"{"type":"transformation","name":"tail","item":"strip",
                "ops":[{"op":"clip","x":1,"y":0,"width":2,"height":1}]}"#
        ));

        let frame = draw_at(&library, "tail", 0).expect("a transformation draws");

        assert_eq!((frame.width, frame.height), (2, 1));
        assert_eq!(pixel(&frame, 0, 0), Rgba::TRANSPARENT);
        assert_eq!(pixel(&frame, 1, 0), Rgba::BLACK);
    }

    #[test]
    fn a_clip_outside_the_picture_is_blank() {
        let library = library(&format!(
            r#"{},{}"#,
            strip(),
            r#"{"type":"transformation","name":"left","item":"strip",
                "ops":[{"op":"clip","x":-1,"y":0,"width":3,"height":1}]}"#
        ));

        let frame = draw_at(&library, "left", 0).expect("a transformation draws");

        assert_eq!((frame.width, frame.height), (3, 1));
        assert_eq!(pixel(&frame, 0, 0), Rgba::TRANSPARENT);
        assert_eq!(pixel(&frame, 1, 0), Rgba::BLACK);
        assert_eq!(pixel(&frame, 2, 0), Rgba::TRANSPARENT);
    }

    #[test]
    fn a_clip_is_applied_in_order() {
        let library = library(&format!(
            r#"{},{}"#,
            strip(),
            r#"{"type":"transformation","name":"tail","item":"strip",
                "ops":[{"op":"clip","x":1,"y":0,"width":2,"height":1},
                        {"op":"clip","x":1,"y":0,"width":1,"height":1}]}"#
        ));

        let frame = draw_at(&library, "tail", 0).expect("a transformation draws");

        assert_eq!((frame.width, frame.height), (1, 1));
        assert_eq!(pixel(&frame, 0, 0), Rgba::BLACK);
    }

    #[test]
    fn a_transformation_of_length_zero_draws_nothing() {
        let library = library(
            r#"{"type":"timeline","name":"nothing","frames":[]},
                {"type":"transformation","name":"same","item":"nothing","ops":[]}"#,
        );

        assert_eq!(draw_at(&library, "same", 0), None);
    }

    #[test]
    #[ignore = "Timeline::draw is not written yet"]
    fn a_transformation_of_a_longer_picture_draws_at_the_tick_wrapped_to_it() {
        // A timeline is drawn by `Timeline::draw`, which is not written yet;
        // this test waits on it.
        let library = library(
            r##"{"type":"sprite","name":"red","classes":["red"],"pixels":["⬛"]},
                {"type":"sprite","name":"blue","classes":["blue"],"pixels":["⬛"]},
                {"type":"timeline","name":"blink","frames":[
                    {"item":"red","duration":2},{"item":"blue","duration":1}]},
                {"type":"transformation","name":"same","item":"blink","ops":[]},
                {"type":"palette","name":"p","colors":[
                    {"class":"red","ink":"#ff0000"},
                    {"class":"blue","ink":"#0000ff"}]}"##,
        );
        let palette = match library.get_item(&name("p")) {
            Some(Item::Palette(palette)) => palette,
            item => panic!("`p` is not a palette: {item:?}"),
        };
        // Not a test of the palette but of the tick wrapped to the
        // timeline: tick 3 is tick 0 of a timeline of length 3.
        let item = library
            .resolve(&ItemRef::new(name("same")))
            .expect("the item is there");
        let palettes = [palette];
        let mut ctx = DrawContext::new(&library, Ticks::new(3), &palettes);

        let frame = item.draw(&mut ctx).expect("the tick is inside the length");

        let Rgba { r, g, b, a } = pixel(&frame, 0, 0);
        assert_eq!((r, g, b, a), (0xff, 0, 0, 0xff));
    }
}
