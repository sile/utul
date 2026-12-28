//! One document: the text of one file, and the items in it.

use alloc::{format, vec, vec::Vec};

use crate::DocumentPath;
use crate::Item;
use crate::ItemName;
use crate::ItemRef;

/// Why the crate refused a document.
///
/// This holds the errors `Document::check` returns for now; the rest come
/// here with the rest of the check.
#[derive(Debug)]
pub enum DocumentError {
    /// Documents named by a document are not in the library yet.
    Missing {
        /// The paths that are not in the library, once each, in order.
        paths: Vec<DocumentPath>,
    },
    /// A document was added at a path the library already holds.
    DuplicatePath {
        /// The path the library already holds a document at.
        path: DocumentPath,
    },
    /// A document was replaced at a path the library holds no document at.
    NotFound {
        /// The path the library holds no document at.
        path: DocumentPath,
    },
    /// A reference names an item no document defines.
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
            Self::Missing { paths } => {
                write!(f, "the library does not hold")?;
                for (index, path) in paths.iter().enumerate() {
                    let separator = if index == 0 { " " } else { ", " };
                    write!(f, "{separator}`{}`", path.as_str())?;
                }
                Ok(())
            }
            Self::DuplicatePath { path } => {
                write!(f, "the library already holds `{}`", path.as_str())
            }
            Self::NotFound { path } => {
                write!(f, "the library holds no document at `{}`", path.as_str())
            }
            Self::UnresolvedReference { item, reference } => {
                write!(f, "`{item}` names {reference}, which no document has")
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

/// One document: the text of one file, read into its items, and the path
/// the file is written at.
///
/// A document knows its own path: a reference written in it is joined to
/// that path at parse, so every name it holds already says which document
/// the item is written in.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Document {
    path: DocumentPath,
    items: Vec<Item>,
}

impl Document {
    /// Reads the text of one document written at `path`.
    ///
    /// Parsing takes the text and the path and nothing else: a document that
    /// names other documents reads the same way whether they exist or not.
    pub fn parse(path: DocumentPath, text: &str) -> Result<Self, nojson::JsonParseError> {
        let json = nojson::RawJson::parse(text)?;
        let mut elements = json.value().to_array()?;
        let header = elements
            .next()
            .ok_or_else(|| json.value().invalid("a document starts with a header"))?;
        read_header(header)?;
        let items = elements
            .map(|value| Item::from_json_value(&path, value))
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
        Ok(Self { path, items })
    }

    /// The path the document is written at.
    pub fn path(&self) -> &DocumentPath {
        &self.path
    }

    /// The items of the document, in the order they are written.
    pub fn items(&self) -> &[Item] {
        &self.items
    }

    /// The item written under `name`, if the document has one.
    pub fn get_item(&self, name: &ItemName) -> Option<&Item> {
        self.items.iter().find(|item| item.name() == name)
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
    /// The document is not checked against a library here: a replaced item
    /// may refer to an item that does not exist, or of the wrong kind. The
    /// document is checked when it is put in a library, with
    /// [`Library::update`](crate::Library::update).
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

    /// The paths to the documents outside this one, once each, in order.
    ///
    /// A name in this document is not a path, and a path written in more
    /// than one item is listed once. The documents themselves are not read:
    /// a path is listed whether or not the file it names exists.
    pub fn external_paths(&self) -> impl Iterator<Item = &DocumentPath> {
        let mut paths = alloc::collections::BTreeSet::new();
        for item in &self.items {
            item.add_paths(&mut paths);
        }
        paths.into_iter()
    }

    /// The paths of the documents this one names that `library` does not
    /// hold, once each, in order.
    ///
    /// The same paths [`external_paths`](Self::external_paths) lists, minus
    /// the ones `library` holds a document at. They are the paths a caller
    /// reads next, before it tries to add this document again.
    pub fn missing_external_paths<'a>(
        &'a self,
        library: &'a crate::Library,
    ) -> impl Iterator<Item = &'a DocumentPath> + 'a {
        self.external_paths()
            .filter(move |path| library.get(path).is_none())
    }

    /// The item a reference points at, with `alias`es followed, or the error
    /// that says why none is reached.
    ///
    /// The library is the one place a written reference becomes the item it
    /// names: [`Library::resolve`](crate::Library::resolve) follows every
    /// alias. Only when it finds nothing does the walk below run, to say
    /// which name was missing or where a cycle starts.
    ///
    /// Every reference already carries the document it names: a name in
    /// this document holds this document's path, and one in another
    /// document holds that document's path joined at parse. So the walk asks
    /// by [`ItemName`] alone, in `library`, whichever document the name is
    /// in.
    ///
    /// An alias whose chain comes back to a name it has already followed is
    /// a [`ReferenceCycle`](DocumentError::ReferenceCycle).
    pub(crate) fn find<'a>(
        item: &ItemName,
        reference: &ItemRef,
        library: &'a crate::Library,
    ) -> Result<&'a Item, DocumentError> {
        if let Some(item) = library.resolve(reference) {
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
            let found = library.get_item(&cursor);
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

    /// Checks this document against `library`.
    ///
    /// Every reference must find an item, and the item it finds must be of a
    /// kind the reference may point at; an `alias` is followed to what it
    /// stands for. A reference that leads back to its own item is an error.
    ///
    /// The pictures put together must fit: a `tilemap`'s tiles must be one
    /// size, a `timeline`'s frames must be one size, a frame must begin
    /// inside its picture, and every length must be a tick count.
    ///
    /// The library must hold every document this one names: the ones it
    /// does not are reported together, before anything is resolved.
    pub fn check(&self, library: &crate::Library) -> Result<(), DocumentError> {
        let missing = self
            .missing_external_paths(library)
            .cloned()
            .collect::<Vec<_>>();
        if !missing.is_empty() {
            return Err(DocumentError::Missing { paths: missing });
        }
        for item in &self.items {
            for (reference, expected) in item.references() {
                let found = Self::find(item.name(), reference, library)?;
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
            self.check_cycles(item, library)?;
        }
        self.check_shapes(library)?;
        Ok(())
    }

    /// The size of the picture `reference` names and how long one turn of it
    /// takes, or `None` if it names no picture.
    fn measure(
        reference: &ItemRef,
        library: &crate::Library,
    ) -> Result<Option<crate::PictureInfo>, DocumentError> {
        let Some(item) = library.resolve(reference) else {
            return Ok(None);
        };
        Self::measure_item(item, library)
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
        library: &crate::Library,
    ) -> Result<Option<crate::PictureInfo>, DocumentError> {
        let Some(item) = library.get_item(item) else {
            return Ok(None);
        };
        Self::measure_item(item, library)
    }

    /// The size of `item` and how long one turn of it takes.
    ///
    /// Every reference `item` makes is resolved in `library`.
    ///
    /// The outer `Err` is a length that does not fit in a tick count.
    pub(crate) fn measure_item(
        item: &Item,
        library: &crate::Library,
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
                        Self::measure(&placement.item, library)?.unwrap_or(crate::PictureInfo {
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
                let Some(mut info) = Self::measure_name(effect.item.name(), library)? else {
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
                    let Some(info) = Self::measure(tile, library)? else {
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
                    let Some(info) = Self::measure_name(frame.item.name(), library)? else {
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
            Item::Tint(tint) => return Self::measure_name(tint.item.name(), library),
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
    fn check_shapes(&self, library: &crate::Library) -> Result<(), DocumentError> {
        for item in &self.items {
            self.check_item_shape(item, library)?;
            // A `palette` and a `rendering` are not pictures: there is no
            // length to work out. Every other item has one, and a length that
            // does not fit is the only `Err` left once the references
            // resolve and make no cycle. An item that names no picture at all
            // is an `alias` of a `rendering`, which is allowed to name one,
            // and has no length of its own.
            Self::measure_item(item, library)?;
        }
        Ok(())
    }

    /// Checks the size and the length of one item.
    fn check_item_shape(&self, item: &Item, library: &crate::Library) -> Result<(), DocumentError> {
        match item {
            Item::Tilemap(tilemap) => {
                let mut cell: Option<crate::Size> = None;
                for tile in tilemap.tiles.lines().iter().flat_map(|line| line.tiles()) {
                    let info = Self::measure(tile, library)?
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
                    let info = Self::measure_name(frame.item.name(), library)?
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
    fn check_cycles(&self, item: &Item, library: &crate::Library) -> Result<(), DocumentError> {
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
                let found = library.resolve(reference).expect("reference was checked");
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
                f.element(nojson::object(|f| item.fmt_json_members(&self.path, f)))?;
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
