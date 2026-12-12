//! One document: the text of one file, and the items in it.

use crate::Item;

/// Why the crate refused a document.
#[derive(Debug)]
pub enum DocumentError {
    /// The text is not JSON, or a value in it breaks one of the language's
    /// rules.
    Json(nojson::JsonParseError),
    /// Two items are written under the same name.
    DuplicateName {
        /// The name both items are written under.
        name: crate::ItemName,
    },
    /// Documents named by a document are not in the workspace yet.
    Missing {
        /// The paths that are not in the workspace, once each, in order.
        paths: Vec<crate::DocumentPath>,
    },
    /// A document was added at a path the workspace already holds.
    DuplicatePath {
        /// The path the workspace already holds a document at.
        path: crate::DocumentPath,
    },
    /// A document was replaced at a path the workspace holds no document at.
    NotFound {
        /// The path the workspace holds no document at.
        path: crate::DocumentPath,
    },
    /// A document the workspace holds has no item of the name asked for.
    ItemNotFound {
        /// The name no item of the document is written under.
        name: crate::ItemName,
    },
    /// An item cannot be taken out while another item names it.
    ItemReferenced {
        /// The name the item to take out is written under.
        name: crate::ItemName,
        /// The item that names it.
        item: crate::ItemName,
        /// The reference, as it is written.
        reference: crate::ItemRef,
    },
    /// A reference names an item no document defines.
    UnresolvedReference {
        /// The item that makes the reference.
        item: crate::ItemName,
        /// The reference, as it is written: a name, and the path if it names
        /// another document.
        reference: crate::ItemRef,
    },
    /// References lead from an item back to itself.
    ReferenceCycle {
        /// The item whose reference the cycle starts from.
        item: crate::ItemName,
        /// Every reference the cycle follows, in order, from the one written
        /// on `item` back to itself: the last names the same item as the
        /// first.
        references: Vec<crate::ItemRef>,
    },
    /// A reference points at an item of a kind it may not point at.
    WrongReferentKind {
        /// The item that makes the reference.
        item: crate::ItemName,
        /// The reference, as it is written.
        reference: crate::ItemRef,
        /// The kind the reference may point at.
        expected: crate::ReferentKind,
        /// The kind of the item it points at.
        actual: crate::ItemKind,
    },
    /// Two pictures that must be the same size are not.
    SizeMismatch {
        /// The item that puts them together.
        item: crate::ItemName,
        /// The reference to the picture that is the other size.
        reference: crate::ItemRef,
        /// The size the pictures before it are.
        expected: crate::Size,
        /// The size this one is.
        actual: crate::Size,
    },
    /// A timeline frame begins at or past the end of the picture it shows.
    StartTooFar {
        /// The item that holds the frame.
        item: crate::ItemName,
        /// The reference to the picture the frame shows.
        reference: crate::ItemRef,
        /// Where in the picture the frame begins.
        start: crate::Ticks,
        /// How long one turn of the picture is.
        duration: crate::Ticks,
    },
    /// A length does not fit in a tick count.
    TicksOverflow {
        /// The item whose length does not fit.
        item: crate::ItemName,
    },
}

impl std::fmt::Display for DocumentError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Json(error) => write!(f, "{error}"),
            Self::DuplicateName { name } => {
                write!(f, "`{name}` is the name of two items")
            }
            Self::Missing { paths } => {
                write!(f, "the workspace does not hold")?;
                for (index, path) in paths.iter().enumerate() {
                    let separator = if index == 0 { " " } else { ", " };
                    write!(f, "{separator}`{}`", path.as_str())?;
                }
                Ok(())
            }
            Self::DuplicatePath { path } => {
                write!(f, "the workspace already holds `{}`", path.as_str())
            }
            Self::NotFound { path } => {
                write!(f, "the workspace holds no document at `{}`", path.as_str())
            }
            Self::ItemNotFound { name } => {
                write!(f, "the document has no item named `{name}`")
            }
            Self::ItemReferenced {
                name,
                item,
                reference,
            } => write!(
                f,
                "`{name}` cannot be taken out: `{item}` names {reference}"
            ),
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
                actual.width, actual.height, expected.width, expected.height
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
        }
    }
}

impl std::error::Error for DocumentError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Json(error) => Some(error),
            Self::DuplicateName { .. }
            | Self::Missing { .. }
            | Self::DuplicatePath { .. }
            | Self::NotFound { .. }
            | Self::ItemNotFound { .. }
            | Self::ItemReferenced { .. }
            | Self::UnresolvedReference { .. }
            | Self::ReferenceCycle { .. }
            | Self::WrongReferentKind { .. }
            | Self::SizeMismatch { .. }
            | Self::StartTooFar { .. }
            | Self::TicksOverflow { .. } => None,
        }
    }
}

/// One document: the text of one file, read into its items.
///
/// A document stands for one file and the items in it, and for nothing
/// beyond that: an item named `name@path` in another file is a name this
/// document uses, not an item it holds.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Document {
    items: Vec<Item>,
}

impl Document {
    /// Reads the text of one document.
    ///
    /// Parsing takes the text and nothing else: a document that names other
    /// documents reads the same way whether they exist or not.
    pub fn parse(text: &str) -> Result<Self, DocumentError> {
        let json = nojson::RawJson::parse(text).map_err(DocumentError::Json)?;
        let mut elements = json.value().to_array().map_err(DocumentError::Json)?;
        let header = elements
            .next()
            .ok_or_else(|| json.value().invalid("a document starts with a header"))
            .map_err(DocumentError::Json)?;
        read_header(header).map_err(DocumentError::Json)?;
        let items = elements
            .map(Item::try_from)
            .collect::<Result<Vec<_>, _>>()
            .map_err(DocumentError::Json)?;
        let mut names = std::collections::BTreeSet::new();
        for item in &items {
            if !names.insert(item.name()) {
                return Err(DocumentError::DuplicateName {
                    name: item.name().clone(),
                });
            }
        }
        Ok(Self { items })
    }

    /// The items of the document, in the order they are written.
    pub fn items(&self) -> &[Item] {
        &self.items
    }

    /// The item written under `name`, if the document has one.
    pub fn item(&self, name: &crate::ItemName) -> Option<&Item> {
        self.items.iter().find(|item| item.name() == name)
    }

    /// The size of the picture `reference` names and how long one turn of it
    /// takes, or `None` if it names no picture.
    ///
    /// The reference is resolved in this document and in `workspace`: every
    /// item it names must be there, and calling this on a document that
    /// [`check`](Self::check) refused may walk a reference that is not there
    /// or leads back to itself.
    ///
    /// The outer `Err` is a length that does not fit in a tick count.
    pub(crate) fn picture_info(
        &self,
        reference: &crate::ItemRef,
        workspace: &crate::Workspace,
    ) -> Result<Option<crate::PictureInfo>, DocumentError> {
        self.measure(reference, workspace)
    }

    /// The size of the picture `reference` names and how long one turn of it
    /// takes.
    ///
    /// The outer `Err` is a length that does not fit in a tick count; the
    /// outer `Ok` with a `None` is a reference that names no picture.
    fn measure(
        &self,
        reference: &crate::ItemRef,
        workspace: &crate::Workspace,
    ) -> Result<Option<crate::PictureInfo>, DocumentError> {
        let (document, item) = match reference.path() {
            None => (self, self.item(reference.name())),
            Some(path) => {
                let Some(document) = workspace.get(path) else {
                    return Ok(None);
                };
                (document, document.item(reference.name()))
            }
        };
        let Some(item) = item else {
            return Ok(None);
        };
        Self::measure_item(document, item, workspace)
    }

    /// The size of `item`, of the document it belongs to, and how long one
    /// turn of it takes.
    ///
    /// Every reference `item` makes is resolved in `document`, the one it
    /// belongs to, and in `workspace`.
    fn measure_item(
        document: &Document,
        item: &Item,
        workspace: &crate::Workspace,
    ) -> Result<Option<crate::PictureInfo>, DocumentError> {
        let overflow = || DocumentError::TicksOverflow {
            item: item.name().clone(),
        };
        let measure = |reference| document.measure(reference, workspace);
        let info = match item {
            Item::Sprite(sprite) => crate::PictureInfo {
                size: sprite.size(),
                duration: crate::Ticks::new(1),
            },
            Item::Composition(composition) => {
                let mut durations = Vec::new();
                for placement in &composition.placements {
                    let info = measure(&placement.item)?.unwrap_or(crate::PictureInfo {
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
            Item::Transformation(transformation) => {
                let Some(mut info) = measure(&transformation.item)? else {
                    return Ok(None);
                };
                for op in &transformation.ops {
                    match op {
                        crate::Op::Clip(clip) => info.size = clip.size,
                    }
                }
                info
            }
            Item::Tilemap(tilemap) => {
                let mut tiles = Vec::new();
                for tile in tilemap.tiles.lines().iter().flat_map(|line| line.tiles()) {
                    let Some(info) = measure(tile)? else {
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
                let size = crate::Size {
                    width: tilemap
                        .tiles
                        .size()
                        .width
                        .checked_mul(cell.size.width)
                        .ok_or_else(overflow)?,
                    height: tilemap
                        .tiles
                        .size()
                        .height
                        .checked_mul(cell.size.height)
                        .ok_or_else(overflow)?,
                };
                let duration = crate::Ticks::lcm_all(tiles.iter().map(|info| info.duration))
                    .ok_or_else(overflow)?;
                crate::PictureInfo { size, duration }
            }
            Item::Timeline(timeline) => {
                let mut shown = Vec::new();
                for frame in &timeline.frames {
                    let Some(info) = measure(&frame.item)? else {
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
            Item::Tint(tint) => return measure(&tint.item),
            Item::Alias(alias) => return measure(&alias.item),
            Item::Palette(_) | Item::Rendering(_) => return Ok(None),
        };
        Ok(Some(info))
    }

    /// The same document with `item` added at the end of it.
    ///
    /// Nothing is checked here: a name the document already has is a
    /// [`DuplicateName`](DocumentError::DuplicateName), and whether `item`
    /// names something that is there is a question about the documents
    /// around it, which [`Workspace`](crate::Workspace) asks.
    pub(crate) fn with_item(&self, item: Item) -> Result<Self, DocumentError> {
        if self.item(item.name()).is_some() {
            return Err(DocumentError::DuplicateName {
                name: item.name().clone(),
            });
        }
        let mut items = self.items.clone();
        items.push(item);
        Ok(Self { items })
    }

    /// The same document with `item` written in place of the item of the same
    /// name.
    ///
    /// Nothing is checked here: a name the document does not have is an
    /// [`ItemNotFound`](DocumentError::ItemNotFound), and what `item` names is
    /// a question for the documents around it.
    pub(crate) fn replacing_item(&self, item: Item) -> Result<Self, DocumentError> {
        let mut items = self.items.clone();
        let at = items
            .iter()
            .position(|written| written.name() == item.name())
            .ok_or_else(|| DocumentError::ItemNotFound {
                name: item.name().clone(),
            })?;
        items[at] = item;
        Ok(Self { items })
    }

    /// The same document with `item` taken out of it.
    ///
    /// Nothing is checked here: a name the document does not have is an
    /// [`ItemNotFound`](DocumentError::ItemNotFound), and whether another item
    /// names the one taken out is a question about the documents around it,
    /// which [`Workspace`](crate::Workspace) asks.
    pub(crate) fn without_item(&self, name: &crate::ItemName) -> Result<Self, DocumentError> {
        let mut items = self.items.clone();
        let at = items
            .iter()
            .position(|item| item.name() == name)
            .ok_or_else(|| DocumentError::ItemNotFound { name: name.clone() })?;
        items.remove(at);
        Ok(Self { items })
    }

    /// The paths to the documents outside this one, once each, in order.
    ///
    /// A name in this document is not a path, and a path written in more than
    /// one item is listed once. The documents themselves are not read: a path
    /// is listed whether or not the file it names exists.
    pub fn external_paths(&self) -> impl Iterator<Item = &crate::DocumentPath> {
        let mut paths = std::collections::BTreeSet::new();
        for item in &self.items {
            item.add_paths(&mut paths);
        }
        paths.into_iter()
    }

    /// The paths this document names that `workspace` does not hold.
    ///
    /// The paths are the ones [`external_paths`](Self::external_paths)
    /// gives, minus the ones the workspace has a document for.
    pub fn missing_external_paths<'a>(
        &'a self,
        workspace: &'a crate::Workspace,
    ) -> impl Iterator<Item = &'a crate::DocumentPath> + 'a {
        self.external_paths()
            .filter(move |path| workspace.get(path).is_none())
    }

    /// Checks this document against `workspace`.
    ///
    /// Every reference must find an item, and the item it finds must be of a
    /// kind the reference may point at; an `alias` is followed to what it
    /// stands for. A reference that leads back to its own item is an error.
    ///
    /// The pictures put together must fit: a `tilemap`'s tiles must be one
    /// size, a `timeline`'s frames must be one size, a frame must begin
    /// inside its picture, and every length must be a tick count.
    ///
    /// The workspace must hold every document this one names: the ones it
    /// does not are reported together, before anything is resolved.
    pub fn check(&self, workspace: &crate::Workspace) -> Result<(), DocumentError> {
        let missing = self
            .missing_external_paths(workspace)
            .cloned()
            .collect::<Vec<_>>();
        if !missing.is_empty() {
            return Err(DocumentError::Missing { paths: missing });
        }
        let names = self.names();
        for item in &self.items {
            for (reference, expected) in item.references() {
                let found = self.find(item.name(), reference, workspace, &names)?;
                if !expected.allows(found) {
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
            self.check_cycles(item, workspace, &names)?;
        }
        self.check_shapes(workspace)?;
        Ok(())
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
    fn check_shapes(&self, workspace: &crate::Workspace) -> Result<(), DocumentError> {
        for item in &self.items {
            self.check_item_shape(item, workspace)?;
            // A `palette` and a `rendering` are not pictures: there is no
            // length to work out. Every other item has one, and a length that
            // does not fit is the only `Err` left once the references
            // resolve and make no cycle. An item that names no picture at all
            // is an `alias` of a `rendering`, which is allowed to name one,
            // and has no length of its own.
            Self::measure_item(self, item, workspace)?;
        }
        Ok(())
    }

    /// Checks the size and the length of one item.
    ///
    /// A picture whose size or length cannot be worked out is one that is
    /// too large to hold: every reference along the way is known to resolve
    /// and the references make no cycle, so the only `None`
    /// [`picture_info`](Self::picture_info) has left to give is a length
    /// that does not fit.
    fn check_item_shape(
        &self,
        item: &Item,
        workspace: &crate::Workspace,
    ) -> Result<(), DocumentError> {
        match item {
            Item::Tilemap(tilemap) => {
                let mut cell: Option<crate::Size> = None;
                for tile in tilemap.tiles.lines().iter().flat_map(|line| line.tiles()) {
                    let info = self.picture_info(tile, workspace)?.ok_or_else(|| {
                        DocumentError::TicksOverflow {
                            item: item.name().clone(),
                        }
                    })?;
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
            }
            Item::Timeline(timeline) => {
                let mut picture: Option<crate::PictureInfo> = None;
                for frame in &timeline.frames {
                    let info = self.picture_info(&frame.item, workspace)?.ok_or_else(|| {
                        DocumentError::TicksOverflow {
                            item: item.name().clone(),
                        }
                    })?;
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
    fn check_cycles(
        &self,
        item: &Item,
        workspace: &crate::Workspace,
        names: &std::collections::BTreeMap<&crate::ItemName, &Item>,
    ) -> Result<(), DocumentError> {
        // Every reference reached so far, in the order they were walked. An
        // item seen again is its own cycle elsewhere, and walking it again
        // would only repeat that walk.
        let mut seen = std::collections::BTreeSet::new();
        let mut stack = vec![(item, Vec::new())];
        while let Some((current, walked)) = stack.pop() {
            for (reference, _) in current.references() {
                let mut walked = walked.clone();
                walked.push(reference.clone());
                if reference.path().is_none() && reference.name() == item.name() {
                    return Err(DocumentError::ReferenceCycle {
                        item: item.name().clone(),
                        references: walked,
                    });
                }
                if !seen.insert(reference.clone()) {
                    continue;
                }
                let found = self.find(item.name(), reference, workspace, names)?;
                stack.push((found, walked));
            }
        }
        Ok(())
    }

    /// A map from every name this document defines to its item.
    fn names(&self) -> std::collections::BTreeMap<&crate::ItemName, &Item> {
        self.items.iter().map(|item| (item.name(), item)).collect()
    }

    /// The item a reference points at, with `alias`es followed.
    ///
    /// An alias whose chain comes back to a reference it has already
    /// followed is a [`ReferenceCycle`](DocumentError::ReferenceCycle), and
    /// so is a chain that leads back into a document it has been through.
    fn find<'a>(
        &'a self,
        item: &crate::ItemName,
        reference: &crate::ItemRef,
        workspace: &'a crate::Workspace,
        names: &std::collections::BTreeMap<&'a crate::ItemName, &'a Item>,
    ) -> Result<&'a Item, DocumentError> {
        // An error names the reference as it is written, so the walk moves a
        // cursor of its own and leaves `reference` alone.
        let mut cursor = reference.clone();
        let mut followed: Vec<crate::ItemRef> = Vec::new();
        loop {
            // A chain that comes back to a reference it has followed is a
            // cycle: the references from where it comes back are the cycle,
            // and the first of them is the one written on `item`.
            if let Some(start) = followed.iter().position(|seen| *seen == cursor) {
                return Err(DocumentError::ReferenceCycle {
                    item: item.clone(),
                    references: followed.split_off(start),
                });
            }
            followed.push(cursor.clone());
            let found = match cursor.path() {
                None => names.get(cursor.name()).copied(),
                Some(path) => workspace.get(path).and_then(|document| {
                    document
                        .items
                        .iter()
                        .find(|found| found.name() == cursor.name())
                }),
            };
            let found = found.ok_or_else(|| DocumentError::UnresolvedReference {
                item: item.clone(),
                reference: reference.clone(),
            })?;
            match found {
                Item::Alias(alias) => cursor = alias.item.clone(),
                _ => return Ok(found),
            }
        }
    }
}

/// The version this crate reads.
const VERSION: &str = "0.1";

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
    if text != VERSION {
        return Err(version.invalid(format!("this crate reads version {VERSION}")));
    }
    Ok(())
}

/// Whether `text` is a run of decimal digits, non-empty.
fn is_digits(text: &str) -> bool {
    !text.is_empty() && text.bytes().all(|byte| byte.is_ascii_digit())
}
