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
                    item.name().local_name()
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
    ///
    /// The name is looked up as it is given: an `alias` is not followed.
    /// [`Document::resolve_item`] follows every alias from a name to the
    /// item at its end.
    pub fn get_item(&self, name: &ItemName) -> Option<&Item> {
        self.items.iter().find(|item| item.name() == name)
    }

    /// The item `name` names, with every `alias` followed.
    ///
    /// The name is looked up as it is written and the chain is followed to
    /// the item at its end. `None` when a name along the way is not in the
    /// document, or when the chain comes back to a name it has already
    /// followed: `Document::check` refuses such a cycle, and a chain that
    /// does cycle ends at no item.
    ///
    /// [`Document::get_item`] looks a name up as it is given and does not
    /// follow an alias; this follows every alias from `name` to the item at
    /// its end.
    pub fn resolve_item(&self, name: &ItemName) -> Option<&Item> {
        let mut name = name;
        let mut followed = alloc::collections::BTreeSet::new();
        loop {
            if !followed.insert(name.clone()) {
                return None;
            }
            match self.get_item(name)? {
                Item::Alias(alias) => name = alias.item.name(),
                item => return Some(item),
            }
        }
    }

    /// The item `reference` resolves to, with every `alias` followed, or
    /// `None` when a name along the way is not in the document.
    ///
    /// The document is the one place a written reference becomes the item
    /// it names: the answer is looked up each time it is asked, with no
    /// index kept from a name to its target. A chain that goes back to a
    /// name already followed is not followed again: `Document::check`
    /// refuses such a cycle. A chain that does cycle ends at no item, so it
    /// gets `None`.
    ///
    /// [`Document::get_item`] looks a name up as it is given and does not
    /// follow an alias; this follows every alias from a reference as it is
    /// written to the item at its end.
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
    /// takes, with every `alias` followed, or `None` if there is no such
    /// picture.
    ///
    /// There is no picture when the document has no item under the name,
    /// and when the item is a `palette` or a `rendering`, which are not
    /// pictures.
    ///
    /// The name is looked up as `get_item` does; what it names is measured
    /// after any alias is followed to it: an alias that ends at a picture
    /// gives that picture's answer.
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

    /// The item a reference points at, with `alias`es followed, or the error
    /// that says why none is reached.
    ///
    /// The document is the one place a written reference becomes the item it
    /// names: [`Document::resolve`](Self::resolve) follows every alias. Only
    /// when it finds nothing does the walk below run, to say which name was
    /// missing or where a cycle starts.
    ///
    /// An alias whose chain comes back to a name it has already followed is
    /// a [`ReferenceCycle`](DocumentError::ReferenceCycle).
    pub(crate) fn find<'a>(
        item: &ItemName,
        reference: &ItemRef,
        document: &'a Document,
    ) -> Result<&'a Item, DocumentError> {
        if let Some(item) = document.resolve(reference) {
            return Ok(item);
        }
        // An error names the reference as it is written, so the walk moves a
        // cursor of its own and leaves `reference` alone.
        let mut cursor = reference.name().clone();
        let mut followed: Vec<ItemRef> = Vec::new();
        loop {
            // A chain that comes back to a name it has followed is a cycle:
            // the references from where it comes back are the cycle, and the
            // first of them is the one written on `item`.
            if let Some(start) = followed.iter().position(|seen| seen.name() == &cursor) {
                return Err(DocumentError::ReferenceCycle {
                    item: item.clone(),
                    references: followed.split_off(start),
                });
            }
            followed.push(ItemRef::new(cursor.clone()));
            let found = document.get_item(&cursor);
            let found = found.ok_or_else(|| DocumentError::UnresolvedReference {
                item: item.clone(),
                reference: reference.clone(),
            })?;
            match found {
                Item::Alias(alias) => cursor = alias.item.name().clone(),
                _ => return Ok(found),
            }
        }
    }

    /// Checks this document on its own.
    ///
    /// Every reference must find an item in the document, and the item it
    /// finds must be of a kind the reference may point at; an `alias` is
    /// followed to what it stands for. A reference that leads back to its
    /// own item is an error.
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
    /// The item is asked for as its name is given, without following an
    /// alias, because an alias is not a picture: where an alias may stand
    /// for one, the reference is resolved first. A `tint` is asked for its
    /// `item` the same way, since a `tint` is a picture of its own.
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
            // An `alias` is not a picture: it is resolved where a reference is
            // written, and what it names is measured there. Only a caller that
            // asked for the alias itself reaches this, and it has no picture
            // to give.
            Item::Alias(_) => return Ok(None),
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
            // resolve and make no cycle. An item that names no picture at all
            // is an `alias` of a `rendering`, which is allowed to name one,
            // and has no length of its own.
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
    ///
    /// An `alias` is followed by [`find`](Self::find), so a cycle of
    /// `alias`es is reported there; this walks the references of the items
    /// that are not aliases, which place, hold, or mark other items, and
    /// which a reference may come back to.
    fn check_cycles(&self, item: &Item) -> Result<(), DocumentError> {
        // The items reached so far, by their resolved name. An item seen
        // again is its own cycle elsewhere, and walking it again would only
        // repeat that walk. Resolved, because two references that reach one
        // item by different names -- through an alias, or from another
        // document -- are the same item.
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

    fn item_name(local_name: &str) -> ItemName {
        ItemName::new(local_name)
    }

    fn reference(local_name: &str) -> ItemRef {
        ItemRef::new(item_name(local_name))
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
    fn resolve_follows_an_alias_to_the_item_it_stands_for() {
        let document = parse(&format!(
            r#"{},
                {{"type":"alias","name":"puss","item":"cat"}}"#,
            sprite("cat")
        ));

        let resolved = document
            .resolve(&reference("puss"))
            .expect("`puss` stands for `cat`");

        assert_eq!(resolved.name(), &item_name("cat"));
    }

    #[test]
    fn resolve_follows_a_chain_of_aliases_to_its_end() {
        let document = parse(
            r#"{"type":"sprite","name":"cat","pixels":["⬛"]},
                {"type":"alias","name":"puss","item":"cat"},
                {"type":"alias","name":"kitty","item":"puss"}"#,
        );

        let resolved = document
            .resolve(&reference("kitty"))
            .expect("`kitty` stands for `cat`");

        assert_eq!(resolved.name(), &item_name("cat"));
    }

    #[test]
    fn resolve_answers_none_for_a_name_the_document_does_not_hold() {
        let document = parse(&sprite("cat"));

        assert_eq!(document.resolve(&reference("dog")), None);
    }

    #[test]
    fn resolve_picture_info_follows_an_alias() {
        let document = parse(
            r#"{"type":"sprite","name":"cat","pixels":["⬛"]},
                {"type":"alias","name":"puss","item":"cat"}"#,
        );

        assert!(document.resolve_picture_info(&item_name("cat")).is_some());
        assert_eq!(
            document.resolve_picture_info(&item_name("puss")),
            document.resolve_picture_info(&item_name("cat"))
        );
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
    fn resolve_item_follows_a_chain_of_aliases_to_its_end() {
        let document = parse(
            r#"{"type":"sprite","name":"cat","pixels":["⬛"]},
                {"type":"alias","name":"puss","item":"cat"},
                {"type":"alias","name":"kitty","item":"puss"}"#,
        );

        let resolved = document
            .resolve_item(&item_name("kitty"))
            .expect("`kitty` stands for `cat`");

        assert_eq!(resolved.name(), &item_name("cat"));
    }

    #[test]
    fn resolve_item_answers_none_for_a_name_the_document_does_not_hold() {
        let document = parse(&sprite("cat"));

        assert_eq!(document.resolve_item(&item_name("dog")), None);
    }

    #[test]
    fn get_item_does_not_follow_an_alias() {
        let document = parse(
            r#"{"type":"sprite","name":"cat","pixels":["⬛"]},
                {"type":"alias","name":"puss","item":"cat"}"#,
        );

        assert_eq!(
            document
                .get_item(&item_name("puss"))
                .map(|item| item.kind()),
            Some(crate::ItemKind::Alias)
        );
    }

    #[test]
    fn resolve_item_follows_an_alias_to_a_rendering() {
        let document = parse(
            r#"{"type":"sprite","name":"cat","pixels":["⬛"]},
                {"type":"rendering","name":"alt","item":"cat"},
                {"type":"alias","name":"main","item":"alt"}"#,
        );

        let rendering = document
            .resolve_item(&item_name("main"))
            .and_then(|item| item.as_rendering())
            .expect("`main` names the rendering `alt`");

        assert_eq!(rendering.name.local_name(), "alt");
    }

    #[test]
    fn as_rendering_answers_none_for_anything_that_is_not_a_rendering() {
        let document = parse(
            r#"{"type":"sprite","name":"cat","pixels":["⬛"]},
                {"type":"rendering","name":"main","item":"cat"},
                {"type":"alias","name":"also","item":"main"}"#,
        );

        let rendering = |name: &str| {
            document
                .resolve_item(&item_name(name))
                .and_then(|item| item.as_rendering())
        };
        assert!(rendering("main").is_some());
        assert!(rendering("also").is_some());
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

        assert_eq!(rendering.name.local_name(), "main");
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
