//! One document: the text of one file, and the items in it.

use alloc::{format, vec, vec::Vec};

use crate::Item;
use crate::ItemName;
use crate::ItemRef;

/// Why the crate refused a document.
///
/// This holds the errors `Document::check` returns for now; the rest come
/// here with the rest of the check.
#[derive(Debug)]
pub enum DocumentError {
    /// A reference names an item the document does not define.
    UnresolvedReference {
        /// The item that makes the reference.
        item: ItemName,
        /// The reference, as it is written.
        reference: ItemRef,
    },
    /// References lead from an item back to itself.
    ReferenceCycle {
        /// The item whose reference the cycle starts from.
        item: ItemName,
        /// Every reference the cycle follows, in order, from the one written
        /// on `item` back to itself: the last names the same item as the
        /// first.
        references: Vec<ItemRef>,
    },
    /// A reference points at an item of a kind it may not point at.
    WrongReferentKind {
        /// The item that makes the reference.
        item: ItemName,
        /// The reference, as it is written.
        reference: ItemRef,
        /// The kind the reference may point at.
        expected: crate::ReferentKind,
        /// The kind of the item it points at.
        actual: crate::ItemKind,
    },
    /// Two pictures that must be the same size are not.
    SizeMismatch {
        /// The item that puts them together.
        item: ItemName,
        /// The reference to the picture that is the other size.
        reference: ItemRef,
        /// The size the pictures before it are.
        expected: crate::Size,
        /// The size this one is.
        actual: crate::Size,
    },
    /// A picture is wider or taller than the limit.
    SizeOverLimit {
        /// The item whose picture is too big.
        item: ItemName,
        /// The size it is.
        size: crate::Size,
    },
    /// A timeline frame begins at or past the end of the picture it shows.
    StartTooFar {
        /// The item that holds the frame.
        item: ItemName,
        /// The reference to the picture the frame shows.
        reference: ItemRef,
        /// Where in the picture the frame begins.
        start: crate::Ticks,
        /// How long one turn of the picture is.
        duration: crate::Ticks,
    },
    /// A length does not fit in a tick count.
    TicksOverflow {
        /// The item whose length does not fit.
        item: ItemName,
    },
    /// A turn was asked for past the end of the picture.
    TickPastEnd {
        /// The item that was drawn.
        item: ItemName,
        /// The turn that was asked for.
        tick: crate::Ticks,
        /// How long one turn of the picture is.
        duration: crate::Ticks,
    },
}

impl core::fmt::Display for DocumentError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::UnresolvedReference { item, reference } => {
                write!(f, "`{item}` names {reference}, which no item has")
            }
            Self::ReferenceCycle { item, references } => {
                write!(f, "`{item}` names")?;
                for reference in references {
                    write!(f, " {reference}, which names")?;
                }
                write!(f, " `{item}`, where the cycle starts")
            }
            Self::WrongReferentKind {
                item,
                reference,
                expected,
                actual,
            } => write!(
                f,
                "`{item}` names {reference}, which is a {actual}, but it must be {expected}"
            ),
            Self::SizeMismatch {
                item,
                reference,
                expected,
                actual,
            } => write!(
                f,
                "`{item}` puts pictures together, and {reference} is {} by {}, but the others are {} by {}",
                actual.width(),
                actual.height(),
                expected.width(),
                expected.height()
            ),
            Self::SizeOverLimit { item, size } => write!(
                f,
                "`{item}` is {size}, and neither side may be over {}",
                crate::Size::MAX
            ),
            Self::StartTooFar {
                item,
                reference,
                start,
                duration,
            } => write!(
                f,
                "`{item}` shows {reference} from tick {}, but one turn of it takes {}",
                start.get(),
                duration.get()
            ),
            Self::TicksOverflow { item } => {
                write!(f, "`{item}` lasts longer than a tick count can hold")
            }
            Self::TickPastEnd {
                item,
                tick,
                duration,
            } => write!(
                f,
                "`{item}` was asked for tick {}, but one turn of it takes {}",
                tick.get(),
                duration.get()
            ),
        }
    }
}

impl core::error::Error for DocumentError {}

/// One document: the text of one file, read into its items.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Document {
    items: Vec<Item>,
}

impl Document {
    /// Reads the text of one document.
    pub fn parse(text: &str) -> Result<Self, nojson::JsonParseError> {
        let json = nojson::RawJson::parse(text)?;
        let mut elements = json.value().to_array()?;
        let header = elements
            .next()
            .ok_or_else(|| json.value().invalid("a document starts with a header"))?;
        read_header(header)?;
        let items = elements
            .map(Item::from_json_value)
            .collect::<Result<Vec<_>, _>>()?;
        let mut names = alloc::collections::BTreeSet::new();
        for item in &items {
            if !names.insert(item.name()) {
                return Err(json.value().invalid(format!(
                    "`{}` is the name of two items",
                    item.name().as_str()
                )));
            }
        }
        Ok(Self { items })
    }

    /// The items of the document, in the order they are written.
    pub fn items(&self) -> &[Item] {
        &self.items
    }

    /// The item written under `name`, if the document has one.
    pub fn get_item(&self, name: &ItemName) -> Option<&Item> {
        self.items.iter().find(|item| item.name() == name)
    }

    /// The item `name` names, or `None` when the document has none under
    /// that name.
    ///
    /// Every item is known by the one name it is defined with, so this reads
    /// the same as [`Document::get_item`].
    pub fn resolve_item(&self, name: &ItemName) -> Option<&Item> {
        self.get_item(name)
    }

    /// The item `reference` resolves to, or `None` when the document has
    /// none under the name it writes.
    ///
    /// The document is the one place a written reference becomes the item it
    /// names: the answer is looked up each time it is asked, with no index
    /// kept from a name to its target.
    pub(crate) fn resolve<'a>(&'a self, reference: &ItemRef) -> Option<&'a Item> {
        self.resolve_item(reference.name())
    }

    /// Draws `rendering` at `tick` into a frame of its picture's size.
    ///
    /// The turn is counted by the caller: a tick outside `0..duration` is
    /// `DocumentError::TickPastEnd`, and the crate never counts a turn around
    /// by itself. A picture of length 0 has no tick inside it, so every tick
    /// is past the end.
    ///
    /// Every reference `rendering` makes is resolved here, not taken to
    /// have been checked when the document was made: `rendering` is a
    /// `&Rendering` the caller holds, and a copy it changed may name what
    /// the document has not, or something that is not a picture. The
    /// failures are `DocumentError`s: a name that is not there, a cycle, or
    /// a reference that ends at the wrong kind of item.
    pub fn draw(
        &self,
        rendering: &crate::Rendering,
        tick: crate::Ticks,
    ) -> Result<crate::Frame, DocumentError> {
        // `rendering` may be a copy the caller changed, so what it names is
        // found here and not taken to have been found when the document was
        // checked: `Document::find` says which name is missing, or what a
        // cycle is, when the walk runs into it.
        let item = Document::find(&rendering.name, &rendering.item, self)?;
        let Some(info) = Document::measure_item(item, self)? else {
            return Err(DocumentError::WrongReferentKind {
                item: rendering.name.clone(),
                reference: rendering.item.clone(),
                expected: crate::ReferentKind::Picture,
                actual: item.kind(),
            });
        };
        let duration = info.duration;
        if tick >= duration {
            return Err(DocumentError::TickPastEnd {
                item: item.name().clone(),
                tick,
                duration,
            });
        }
        let mut palettes: Vec<&crate::Palette> = Vec::new();
        for reference in &rendering.palettes {
            let found = Document::find(&rendering.name, reference, self)?;
            match found {
                Item::Palette(palette) => palettes.push(palette),
                other => {
                    return Err(DocumentError::WrongReferentKind {
                        item: rendering.name.clone(),
                        reference: reference.clone(),
                        expected: crate::ReferentKind::Palette,
                        actual: other.kind(),
                    });
                }
            }
        }
        let mut ctx = crate::item::DrawContext::new(self, tick, &palettes);
        let frame = match item.draw(&mut ctx) {
            Some(frame) => frame,
            // The only picture that draws nothing at an inside tick is one
            // `item.draw` refuses; `tick < duration` rules that out.
            None => unreachable!("a picture whose tick is inside its length draws a frame"),
        };
        Ok(frame)
    }

    /// The size of the picture `name` names and how long one turn of it
    /// takes, or `None` if there is no such picture.
    ///
    /// There is no picture when the document has no item under the name,
    /// and when the item is a `palette` or a `rendering`, which are not
    /// pictures.
    pub fn resolve_picture_info(&self, name: &ItemName) -> Option<crate::PictureInfo> {
        let item = self.resolve_item(name)?;
        Document::measure_item(item, self).ok().flatten()
    }

    /// Puts `item` in place of the item written under the same name, and
    /// returns whether there was one.
    ///
    /// The name is how the item is found: `item` replaces the item of the
    /// document whose name is `item.name()`, wherever that item stands. A
    /// name the document does not hold changes nothing and returns `false`.
    /// The replacement keeps the document's invariant that no two items
    /// share a name, since the name it replaces is the one it brings.
    ///
    /// The document is not checked here: a replaced item may refer to an
    /// item that does not exist, or of the wrong kind. Check the document
    /// afterwards with [`Document::check`].
    pub fn update_item(&mut self, item: Item) -> bool {
        let Some(at) = self
            .items
            .iter()
            .position(|held| held.name() == item.name())
        else {
            return false;
        };
        self.items[at] = item;
        true
    }

    /// The item a reference points at, or the error that says the name is
    /// not in the document.
    ///
    /// The reference is looked up as it is written; there is no second name
    /// for an item. A reference that comes back to the item it is written in
    /// is a [`ReferenceCycle`](DocumentError::ReferenceCycle), and it is
    /// reported by [`check_cycles`](Self::check_cycles).
    pub(crate) fn find<'a>(
        item: &ItemName,
        reference: &ItemRef,
        document: &'a Document,
    ) -> Result<&'a Item, DocumentError> {
        document
            .resolve(reference)
            .ok_or_else(|| DocumentError::UnresolvedReference {
                item: item.clone(),
                reference: reference.clone(),
            })
    }

    /// Checks this document on its own.
    ///
    /// Every reference must find an item in the document, and the item it
    /// finds must be of a kind the reference may point at. A reference that
    /// leads back to its own item is an error.
    ///
    /// The pictures put together must fit: a `tilemap`'s tiles must be one
    /// size, a `timeline`'s frames must be one size, a frame must begin
    /// inside its picture, and every length must be a tick count.
    ///
    pub fn check(&self) -> Result<(), DocumentError> {
        for item in &self.items {
            for (reference, expected) in item.references() {
                let found = Self::find(item.name(), reference, self)?;
                if !expected.allows_kind(found.kind()) {
                    return Err(DocumentError::WrongReferentKind {
                        item: item.name().clone(),
                        reference: reference.clone(),
                        expected,
                        actual: found.kind(),
                    });
                }
            }
        }
        for item in &self.items {
            self.check_cycles(item)?;
        }
        self.check_shapes()?;
        Ok(())
    }

    /// The size of the picture `reference` names and how long one turn of it
    /// takes, or `None` if it names no picture.
    fn measure(
        reference: &ItemRef,
        document: &Document,
    ) -> Result<Option<crate::PictureInfo>, DocumentError> {
        let Some(item) = document.resolve(reference) else {
            return Ok(None);
        };
        Self::measure_item(item, document)
    }

    /// The size of the picture `item` names and how long one turn of it
    /// takes, or `None` if it names no picture.
    ///
    /// A `tint` is asked for its `item` by its name, since a `tint` is a
    /// picture of its own.
    fn measure_name(
        item: &ItemName,
        document: &Document,
    ) -> Result<Option<crate::PictureInfo>, DocumentError> {
        let Some(item) = document.get_item(item) else {
            return Ok(None);
        };
        Self::measure_item(item, document)
    }

    /// The size of `item` and how long one turn of it takes.
    ///
    /// Every reference `item` makes is resolved in `document`.
    ///
    /// The outer `Err` is a length that does not fit in a tick count.
    pub(crate) fn measure_item(
        item: &Item,
        document: &Document,
    ) -> Result<Option<crate::PictureInfo>, DocumentError> {
        let overflow = || DocumentError::TicksOverflow {
            item: item.name().clone(),
        };
        let info = match item {
            Item::Sprite(sprite) => crate::PictureInfo {
                size: sprite.size(),
                duration: crate::Ticks::new(1),
            },
            Item::Composition(composition) => {
                let mut durations = Vec::new();
                for placement in &composition.placements {
                    let info =
                        Self::measure(&placement.item, document)?.unwrap_or(crate::PictureInfo {
                            size: crate::Size::EMPTY,
                            duration: crate::Ticks::new(1),
                        });
                    durations.push(info.duration);
                }
                crate::PictureInfo {
                    size: composition.size,
                    duration: crate::Ticks::lcm_all(durations).ok_or_else(overflow)?,
                }
            }
            Item::Effect(effect) => {
                let Some(mut info) = Self::measure_name(effect.item.name(), document)? else {
                    return Ok(None);
                };
                for op in &effect.ops {
                    match op {
                        crate::Op::Clip(clip) => info.size = clip.size,
                    }
                }
                info
            }
            Item::Tilemap(tilemap) => {
                let mut tiles = Vec::new();
                for tile in tilemap.tiles.lines().iter().flat_map(|line| line.tiles()) {
                    let Some(info) = Self::measure(tile, document)? else {
                        return Ok(None);
                    };
                    tiles.push(info);
                }
                let Some(cell) = tiles.first() else {
                    return Ok(Some(crate::PictureInfo {
                        size: crate::Size::EMPTY,
                        duration: crate::Ticks::new(1),
                    }));
                };
                let width = tilemap
                    .tiles
                    .size()
                    .width()
                    .checked_mul(cell.size.width())
                    .ok_or_else(overflow)?;
                let height = tilemap
                    .tiles
                    .size()
                    .height()
                    .checked_mul(cell.size.height())
                    .ok_or_else(overflow)?;
                let size = crate::Size::new(width, height);
                let duration = crate::Ticks::lcm_all(tiles.iter().map(|info| info.duration))
                    .ok_or_else(overflow)?;
                crate::PictureInfo { size, duration }
            }
            Item::Timeline(timeline) => {
                let mut shown = Vec::new();
                for frame in &timeline.frames {
                    let Some(info) = Self::measure_name(frame.item.name(), document)? else {
                        return Ok(None);
                    };
                    shown.push(info);
                }
                let Some(first) = shown.first() else {
                    return Ok(Some(crate::PictureInfo {
                        size: crate::Size::EMPTY,
                        duration: crate::Ticks::new(0),
                    }));
                };
                let duration = timeline
                    .frames
                    .iter()
                    .map(|frame| frame.duration.get() as u64)
                    .sum::<u64>();
                let duration = u32::try_from(duration).map_err(|_| overflow())?;
                crate::PictureInfo {
                    size: first.size,
                    duration: crate::Ticks::new(duration),
                }
            }
            Item::Tint(tint) => return Self::measure_name(tint.item.name(), document),
            Item::Palette(_) | Item::Rendering(_) => return Ok(None),
        };
        Ok(Some(info))
    }

    /// Checks that every picture is well formed in its size and its length.
    ///
    /// A `tilemap`'s tiles must all be the same size, and so must a
    /// `timeline`'s frames; a frame's `start` must be inside the picture it
    /// shows; and every length and size must fit in the numbers that hold
    /// them.
    ///
    /// This runs after every reference is known to resolve, so it walks
    /// references without the checks [`check`](Self::check) makes.
    fn check_shapes(&self) -> Result<(), DocumentError> {
        for item in &self.items {
            self.check_item_shape(item)?;
            // A `palette` and a `rendering` are not pictures: there is no
            // length to work out. Every other item has one, and a length that
            // does not fit is the only `Err` left once the references
            // resolve and make no cycle.
            Self::measure_item(item, self)?;
        }
        Ok(())
    }

    /// Checks the size and the length of one item.
    fn check_item_shape(&self, item: &Item) -> Result<(), DocumentError> {
        match item {
            Item::Tilemap(tilemap) => {
                let mut cell: Option<crate::Size> = None;
                for tile in tilemap.tiles.lines().iter().flat_map(|line| line.tiles()) {
                    let info = Self::measure(tile, self)?
                        .expect("check resolved every reference before the shapes");
                    match cell {
                        None => cell = Some(info.size),
                        Some(expected) if expected != info.size => {
                            return Err(DocumentError::SizeMismatch {
                                item: item.name().clone(),
                                reference: tile.clone(),
                                expected,
                                actual: info.size,
                            });
                        }
                        Some(_) => {}
                    }
                }
                if let Some(cell) = cell {
                    let cells = tilemap.tiles.size();
                    let size = crate::Size::new(
                        cells.width().saturating_mul(cell.width()),
                        cells.height().saturating_mul(cell.height()),
                    );
                    if size.is_over_limit() {
                        return Err(DocumentError::SizeOverLimit {
                            item: item.name().clone(),
                            size,
                        });
                    }
                }
            }
            Item::Timeline(timeline) => {
                let mut picture: Option<crate::PictureInfo> = None;
                for frame in &timeline.frames {
                    let info = Self::measure_name(frame.item.name(), self)?
                        .expect("check resolved every reference before the shapes");
                    if frame.start >= info.duration {
                        return Err(DocumentError::StartTooFar {
                            item: item.name().clone(),
                            reference: frame.item.clone(),
                            start: frame.start,
                            duration: info.duration,
                        });
                    }
                    match picture {
                        None => picture = Some(info),
                        Some(shown) if shown.size != info.size => {
                            return Err(DocumentError::SizeMismatch {
                                item: item.name().clone(),
                                reference: frame.item.clone(),
                                expected: shown.size,
                                actual: info.size,
                            });
                        }
                        Some(_) => {}
                    }
                }
            }
            _ => {}
        }
        Ok(())
    }

    /// Walks from `item` through every reference it makes, and reports a
    /// walk that comes back to it.
    fn check_cycles(&self, item: &Item) -> Result<(), DocumentError> {
        // The items reached so far, by their name. An item seen again is its
        // own cycle elsewhere, and walking it again would only repeat that
        // walk.
        let mut seen = alloc::collections::BTreeSet::new();
        let mut stack = vec![(item, Vec::new())];
        while let Some((current, walked)) = stack.pop() {
            for (reference, _) in current.references() {
                let mut walked = walked.clone();
                walked.push(reference.clone());
                let found = self.resolve(reference).expect("reference was checked");
                if found.name() == item.name() {
                    return Err(DocumentError::ReferenceCycle {
                        item: item.name().clone(),
                        references: walked,
                    });
                }
                if !seen.insert(found.name().clone()) {
                    continue;
                }
                stack.push((found, walked));
            }
        }
        Ok(())
    }
}

impl nojson::DisplayJson for Document {
    fn fmt(&self, f: &mut nojson::JsonFormatter<'_, '_>) -> core::fmt::Result {
        f.array(|f| {
            f.element(nojson::json(|f| {
                f.set_indent_size(0);
                f.value(nojson::object(|f| f.member("utul", crate::FORMAT_VERSION)))
            }))?;
            for item in &self.items {
                f.element(nojson::object(|f| item.fmt_json_members(f)))?;
            }
            Ok(())
        })
    }
}

/// Checks the first element of a document: an object holding `utul` and
/// nothing else, whose value is the version this crate reads.
fn read_header(value: nojson::RawJsonValue<'_, '_>) -> Result<(), nojson::JsonParseError> {
    crate::check_members(value, &["utul"])?;
    let version = value.to_member("utul")?.required()?;
    let text = version.to_unquoted_string_str()?;
    let text: &str = text.as_ref();
    let (major, minor) = text
        .split_once('.')
        .ok_or_else(|| version.invalid("the version is `major.minor`"))?;
    if !is_digits(major) || !is_digits(minor) {
        return Err(version.invalid("the version is `major.minor`"));
    }
    if text != crate::FORMAT_VERSION {
        return Err(version.invalid(format!(
            "this crate reads version {}",
            crate::FORMAT_VERSION
        )));
    }
    Ok(())
}

/// Whether `text` is a run of decimal digits, non-empty.
fn is_digits(text: &str) -> bool {
    !text.is_empty() && text.bytes().all(|byte| byte.is_ascii_digit())
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::{format, string::String, vec};

    const HEADER: &str = r#"{"utul":"0.1"}"#;

    fn parse(items: &str) -> Document {
        Document::parse(&format!("[{HEADER},{items}]")).expect("the document is valid")
    }

    fn item_name(text: &str) -> ItemName {
        ItemName::new(text)
    }

    fn reference(name: &str) -> ItemRef {
        ItemRef::new(item_name(name))
    }

    fn sprite(name: &str) -> String {
        format!(r#"{{"type":"sprite","name":"{name}","pixels":["⬛⬜"]}}"#)
    }

    #[test]
    fn resolve_names_the_item_a_reference_names() {
        let document = parse(&sprite("cat"));

        let resolved = document.resolve(&reference("cat")).expect("`cat` is there");

        assert_eq!(resolved.name(), &item_name("cat"));
    }

    #[test]
    fn resolve_answers_none_for_a_name_the_document_does_not_hold() {
        let document = parse(&sprite("cat"));

        assert_eq!(document.resolve(&reference("dog")), None);
    }

    #[test]
    fn resolve_item_names_the_item_the_name_names() {
        let document = parse(&sprite("cat"));

        let resolved = document
            .resolve_item(&item_name("cat"))
            .expect("`cat` is there");

        assert_eq!(resolved.name(), &item_name("cat"));
    }

    #[test]
    fn resolve_item_answers_none_for_a_name_the_document_does_not_hold() {
        let document = parse(&sprite("cat"));

        assert_eq!(document.resolve_item(&item_name("dog")), None);
    }

    #[test]
    fn as_rendering_answers_none_for_anything_that_is_not_a_rendering() {
        let document = parse(
            r#"{"type":"sprite","name":"cat","pixels":["⬛"]},
                {"type":"rendering","name":"main","item":"cat"}"#,
        );

        let rendering = |name: &str| {
            document
                .resolve_item(&item_name(name))
                .and_then(|item| item.as_rendering())
        };
        assert!(rendering("main").is_some());
        assert_eq!(rendering("cat"), None);
        assert_eq!(rendering("dog"), None);
    }

    #[test]
    fn as_rendering_answers_the_rendering_it_names() {
        let document = parse(
            r#"{"type":"sprite","name":"cat","pixels":["⬛"]},
                {"type":"rendering","name":"main","item":"cat"}"#,
        );

        let rendering = document
            .resolve_item(&item_name("main"))
            .and_then(|item| item.as_rendering())
            .expect("the rendering is there");

        assert_eq!(rendering.name.as_str(), "main");
    }

    #[test]
    fn draw_paints_a_sprite_with_its_palettes() {
        let document = parse(
            r##"{"type":"sprite","name":"cat","pixels":["⬛⬜"]},
                {"type":"palette","name":"colors",
                 "colors":[{"ink":"#ff0000","blank":"#0000ff"}]},
                {"type":"rendering","name":"main","item":"cat",
                 "palettes":["colors"]}"##,
        );
        let rendering = document
            .resolve_item(&item_name("main"))
            .and_then(|item| item.as_rendering())
            .expect("the rendering is there");

        let frame = document
            .draw(rendering, crate::Ticks::new(0))
            .expect("tick 0 is inside the length");

        assert_eq!((frame.width, frame.height), (2, 1));
        assert_eq!(
            frame.pixels,
            vec![
                crate::Rgba {
                    r: 0xff,
                    g: 0,
                    b: 0,
                    a: 0xff
                },
                crate::Rgba {
                    r: 0,
                    g: 0,
                    b: 0xff,
                    a: 0xff
                },
            ]
        );
    }

    #[test]
    fn draw_refuses_a_rendering_changed_to_name_no_picture() {
        let document = parse(
            r#"{"type":"sprite","name":"cat","pixels":["⬛"]},
                {"type":"rendering","name":"main","item":"cat"}"#,
        );
        let mut changed = document
            .resolve_item(&item_name("main"))
            .and_then(|item| item.as_rendering())
            .expect("the rendering is there")
            .clone();
        changed.item = reference("dog");

        let error = document
            .draw(&changed, crate::Ticks::new(0))
            .expect_err("`dog` is nowhere");

        assert!(
            matches!(
                &error,
                DocumentError::UnresolvedReference { item, reference }
                    if *item == item_name("main")
                        && *reference == self::reference("dog")
            ),
            "`dog` is unresolved: {error}"
        );
    }

    #[test]
    fn draw_refuses_a_rendering_changed_to_name_a_non_picture() {
        let document = parse(
            r##"{"type":"sprite","name":"cat","pixels":["⬛"]},
                {"type":"palette","name":"colors",
                 "colors":[{"ink":"#ff0000"}]},
                {"type":"rendering","name":"main","item":"cat"}"##,
        );
        let mut changed = document
            .resolve_item(&item_name("main"))
            .and_then(|item| item.as_rendering())
            .expect("the rendering is there")
            .clone();
        changed.item = reference("colors");

        let error = document
            .draw(&changed, crate::Ticks::new(0))
            .expect_err("a palette is not a picture");

        assert!(
            matches!(
                &error,
                DocumentError::WrongReferentKind { item, reference, expected, actual }
                    if *item == item_name("main")
                        && *reference == self::reference("colors")
                        && *expected == crate::ReferentKind::Picture
                        && *actual == crate::ItemKind::Palette
            ),
            "a palette is not a picture: {error}"
        );
    }

    #[test]
    fn draw_refuses_a_rendering_changed_to_name_a_non_palette() {
        let document = parse(
            r#"{"type":"sprite","name":"cat","pixels":["⬛"]},
                {"type":"rendering","name":"main","item":"cat"}"#,
        );
        let mut changed = document
            .resolve_item(&item_name("main"))
            .and_then(|item| item.as_rendering())
            .expect("the rendering is there")
            .clone();
        changed.palettes = vec![reference("cat")];

        let error = document
            .draw(&changed, crate::Ticks::new(0))
            .expect_err("a sprite is not a palette");

        assert!(
            matches!(
                &error,
                DocumentError::WrongReferentKind { item, reference, expected, actual }
                    if *item == item_name("main")
                        && *reference == self::reference("cat")
                        && *expected == crate::ReferentKind::Palette
                        && *actual == crate::ItemKind::Sprite
            ),
            "a sprite is not a palette: {error}"
        );
    }

    #[test]
    fn draw_refuses_a_tick_past_the_end() {
        let document = parse(
            r#"{"type":"sprite","name":"cat","pixels":["⬛"]},
                {"type":"rendering","name":"main","item":"cat"}"#,
        );
        let rendering = document
            .resolve_item(&item_name("main"))
            .and_then(|item| item.as_rendering())
            .expect("the rendering is there");

        let error = document
            .draw(rendering, crate::Ticks::new(1))
            .expect_err("a sprite lasts one tick");

        assert!(
            matches!(
                &error,
                DocumentError::TickPastEnd {
                    item,
                    tick,
                    duration,
                } if *item == item_name("cat")
                    && *tick == crate::Ticks::new(1)
                    && *duration == crate::Ticks::new(1)
            ),
            "the tick is past the end: {error}"
        );
    }
}
