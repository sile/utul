//! A timeline: pictures shown one after another in time.

use alloc::vec::Vec;

use crate::Frame;
use crate::{DocumentPath, ItemName, ItemRef, Ticks};

/// One picture a timeline shows, and when.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TimelineFrame {
    /// The picture to show.
    pub item: ItemRef,
    /// Where in the picture playback begins. It is lower than the picture.
    pub start: Ticks,
    /// How long the picture is shown. May be 0.
    pub duration: Ticks,
}

impl TimelineFrame {
    /// Reads a frame written in the document at `path`.
    pub(crate) fn from_json_value(
        path: &DocumentPath,
        value: nojson::RawJsonValue<'_, '_>,
    ) -> Result<Self, nojson::JsonParseError> {
        crate::check_members(value, &["item", "start", "duration"])?;
        let start = match value.to_member("start")?.optional() {
            Some(start) => start.try_into()?,
            None => Ticks::new(0),
        };
        let duration = match value.to_member("duration")?.optional() {
            Some(duration) => duration.try_into()?,
            None => Ticks::new(1),
        };
        Ok(Self {
            item: ItemRef::from_json_member(path, value, "item")?,
            start,
            duration,
        })
    }

    /// Writes the frame as it is written in the document at `path`.
    ///
    /// A frame is a short object, so it is written on one line: the indent
    /// size is set to 0 here.
    pub(crate) fn fmt_json_value(
        &self,
        path: &DocumentPath,
        f: &mut nojson::JsonFormatter<'_, '_>,
    ) -> core::fmt::Result {
        f.set_indent_size(0);
        f.object(|f| {
            self.item.fmt_json_member(path, f, "item")?;
            if self.start.get() != 0 {
                f.member("start", self.start)?;
            }
            if self.duration.get() != 1 {
                f.member("duration", self.duration)?;
            }
            Ok(())
        })
    }
}

/// Pictures shown one after another in time.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Timeline {
    /// The name the timeline is defined under.
    pub name: ItemName,
    /// The pictures shown, in order.
    pub frames: Vec<TimelineFrame>,
}

impl Timeline {
    /// Reads a timeline written in the document at `path`.
    pub(crate) fn from_json_value(
        path: &DocumentPath,
        value: nojson::RawJsonValue<'_, '_>,
    ) -> Result<Self, nojson::JsonParseError> {
        crate::check_members(value, &["type", "name", "frames"])?;
        Ok(Self {
            name: ItemName::from_json_member(path, value)?,
            frames: value
                .to_member("frames")?
                .required()?
                .to_array()?
                .map(|value| TimelineFrame::from_json_value(path, value))
                .collect::<Result<Vec<_>, _>>()?,
        })
    }

    /// Writes the timeline's members as they are written in the document at
    /// `path`.
    pub(crate) fn fmt_json_members(
        &self,
        path: &DocumentPath,
        f: &mut nojson::JsonObjectFormatter<'_, '_, '_>,
    ) -> core::fmt::Result {
        self.name.fmt_json_member(f)?;
        f.member(
            "frames",
            nojson::json(|f| {
                f.array(|f| {
                    for frame in &self.frames {
                        f.element(nojson::json(|f| frame.fmt_json_value(path, f)))?;
                    }
                    Ok(())
                })
            }),
        )
    }

    /// Draws the frame shown at `ctx.tick()`, with the turn the frame is
    /// drawn at set to where playback is in the picture it shows.
    ///
    /// The frames are shown in order, each for its `duration` ticks: a
    /// frame with `duration` 0 is never shown and is passed over. The tick
    /// is taken to be inside `0..duration`, where `duration` is the sum of
    /// the frames' `duration`s, as the caller has measured it.
    ///
    /// A frame opens on its picture's tick `start` and goes on from there;
    /// a `duration` running past the picture's last tick loops round to tick
    /// 0, not to `start`. The picture is drawn at that tick, and the frame
    /// is handed back as it is drawn.
    ///
    /// A timeline of length 0 is turned away before it gets here: the
    /// caller measures the length and draws nothing for it.
    pub(crate) fn draw(&self, ctx: &mut crate::item::DrawContext) -> Option<Frame> {
        let mut rest = ctx.tick().get();
        for frame in &self.frames {
            if rest < frame.duration.get() {
                let inside = ctx
                    .library()
                    .resolve(&frame.item)
                    .expect("the reference was checked");
                let duration = crate::Document::measure_item(inside, ctx.library())
                    .expect("the length was checked when the document was taken")
                    .expect("a picture a timeline frame shows has a length")
                    .duration;
                let tick = (frame.start.get() + rest) % duration.get();
                return ctx.with_tick(Ticks::new(tick), |ctx| inside.draw(ctx));
            }
            rest -= frame.duration.get();
        }
        unreachable!("the tick is inside the length of the timeline")
    }
}

#[cfg(test)]
mod tests {
    use crate::item::DrawContext;
    use crate::{Document, DocumentPath, Item, ItemName, ItemRef, Library, Rgba, Ticks};
    use alloc::{format, string::String, vec, vec::Vec};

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

    fn palette<'a>(library: &'a Library, local_name: &str) -> &'a crate::Palette {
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

    fn pixel(frame: &crate::Frame, x: u32, y: u32) -> Rgba {
        frame.pixels[y as usize * frame.width as usize + x as usize]
    }

    /// A one-pixel square of `color` in palette `p`'s class `color`.
    fn square(color: &str) -> String {
        format!(r#"{{"type":"sprite","name":"{color}","classes":["{color}"],"pixels":["⬛"]}}"#)
    }

    const RED_BLUE_PALETTE: &str = r##"{"type":"palette","name":"p","colors":[
        {"class":"red","ink":"#ff0000"},{"class":"blue","ink":"#0000ff"}]}"##;

    fn draw_with_palette(library: &Library, local_name: &str, tick: u32) -> Option<crate::Frame> {
        let p = palette(library, "p");
        let item = library
            .resolve(&ItemRef::new(name(local_name)))
            .expect("the item is there");
        let palettes = [p];
        let mut ctx = DrawContext::new(library, Ticks::new(tick), &palettes);
        item.draw(&mut ctx)
    }

    #[test]
    fn a_frame_is_shown_for_its_duration() {
        let library = library(&format!(
            r#"{},{},{RED_BLUE_PALETTE},
                {{"type":"timeline","name":"blink","frames":[
                    {{"item":"red","duration":2}},{{"item":"blue","duration":1}}]}}"#,
            square("red"),
            square("blue")
        ));

        for tick in [0, 1] {
            let frame = draw_with_palette(&library, "blink", tick).unwrap();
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
        let frame = draw_with_palette(&library, "blink", 2).unwrap();
        assert_eq!(
            pixel(&frame, 0, 0),
            Rgba {
                r: 0,
                g: 0,
                b: 255,
                a: 255
            }
        );
    }

    #[test]
    fn a_frame_with_duration_zero_shows_nothing() {
        let library = library(&format!(
            r#"{},{},{RED_BLUE_PALETTE},
                {{"type":"timeline","name":"blink","frames":[
                    {{"item":"red","duration":0}},
                    {{"item":"blue","duration":1}}]}}"#,
            square("red"),
            square("blue")
        ));

        let frame = draw_with_palette(&library, "blink", 0).unwrap();
        assert_eq!(
            pixel(&frame, 0, 0),
            Rgba {
                r: 0,
                g: 0,
                b: 255,
                a: 255
            }
        );
    }

    #[test]
    fn a_timeline_of_length_zero_draws_nothing() {
        let library = library(
            r#"{"type":"sprite","name":"red","classes":["red"],"pixels":["⬛"]},
                {"type":"timeline","name":"empty","frames":[]},
                {"type":"timeline","name":"zero","frames":[
                    {"item":"red","duration":0}]}"#,
        );

        assert_eq!(draw_at(&library, "empty", 0), None);
        assert_eq!(draw_at(&library, "zero", 0), None);
    }

    #[test]
    fn a_frame_opens_on_its_start() {
        // `red` is shown for 2 ticks and `blue` for 3, opened at tick 1; a
        // picture 1 tick long can be opened at only tick 0, so the opened
        // picture here is the timeline below.
        let library = library(
            r##"{"type":"sprite","name":"r","classes":["red"],"pixels":["⬛"]},
                {"type":"sprite","name":"b","classes":["blue"],"pixels":["⬛"]},
                {"type":"timeline","name":"inner","frames":[
                    {"item":"r","duration":2},{"item":"b","duration":1}]},
                {"type":"timeline","name":"outer","frames":[
                    {"item":"inner","start":1,"duration":3}]},
                {"type":"palette","name":"p","colors":[
                    {"class":"red","ink":"#ff0000"},{"class":"blue","ink":"#0000ff"}]}"##,
        );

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
        // Tick 1 of `inner` is `r`, tick 2 is `b`, and then it loops
        // round to tick 0, which is `r` again (not `start`, which is also
        // `r` here, so only tick 2 shows the loop).
        let shown: Vec<_> = [0, 1, 2]
            .iter()
            .map(|&tick| pixel(&draw_with_palette(&library, "outer", tick).unwrap(), 0, 0))
            .collect();
        assert_eq!(shown, vec![red, blue, red]);
    }

    #[test]
    fn a_duration_past_the_picture_loops_round_to_tick_zero_not_start() {
        let library = library(
            r##"{"type":"sprite","name":"r","classes":["red"],"pixels":["⬛"]},
                {"type":"sprite","name":"b","classes":["blue"],"pixels":["⬛"]},
                {"type":"timeline","name":"inner","frames":[
                    {"item":"r","duration":1},{"item":"b","duration":2}]},
                {"type":"timeline","name":"outer","frames":[
                    {"item":"inner","start":1,"duration":6}]},
                {"type":"palette","name":"p","colors":[
                    {"class":"red","ink":"#ff0000"},{"class":"blue","ink":"#0000ff"}]}"##,
        );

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
        // `inner` is `r` at tick 0 and `b` at ticks 1 and 2. Opened at 1,
        // outer tick 0 is tick 1 (`b`), tick 1 is tick 2 (`b`), tick 2
        // loops to tick 0 (`r`), tick 3 is tick 1 (`b`) again.
        let shown: Vec<_> = (0..4)
            .map(|tick| pixel(&draw_with_palette(&library, "outer", tick).unwrap(), 0, 0))
            .collect();
        assert_eq!(shown, vec![blue, blue, red, blue]);
    }

    #[test]
    fn a_nested_timeline_draws_the_tick_it_is_handed() {
        let library = library(
            r##"{"type":"sprite","name":"r","classes":["red"],"pixels":["⬛"]},
                {"type":"sprite","name":"b","classes":["blue"],"pixels":["⬛"]},
                {"type":"timeline","name":"inner","frames":[
                    {"item":"r","duration":1},{"item":"b","duration":1}]},
                {"type":"timeline","name":"outer","frames":[
                    {"item":"inner","duration":1},{"item":"r","duration":1}]},
                {"type":"palette","name":"p","colors":[
                    {"class":"red","ink":"#ff0000"},{"class":"blue","ink":"#0000ff"}]}"##,
        );

        // The outer tick is handed down to the frame as it stands: tick 1
        // is the second frame, which is `r`.
        let frame = draw_with_palette(&library, "outer", 1).unwrap();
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
