//! One document: the text of one file, and the items in it.

use crate::tmp::{DocumentPath, Item, ItemName, ItemRef};

/// Why the crate refused a document.
///
/// This holds the errors the walk of a document returns for now; the rest
/// come here with `Document::check`.
#[derive(Debug)]
pub enum DocumentError {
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
}

impl std::fmt::Display for DocumentError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::UnresolvedReference { item, reference } => {
                write!(
                    f,
                    "`{}` names {reference}, which no document has",
                    item.local_name()
                )
            }
            Self::ReferenceCycle { item, references } => {
                write!(f, "`{}` names", item.local_name())?;
                for reference in references {
                    write!(f, " {}, which names", reference.name().local_name())?;
                }
                write!(f, " `{}`, where the cycle starts", item.local_name())
            }
        }
    }
}

impl std::error::Error for DocumentError {}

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
        let mut names = std::collections::BTreeSet::new();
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

    /// The paths to the documents outside this one, once each, in order.
    ///
    /// A name in this document is not a path, and a path written in more
    /// than one item is listed once. The documents themselves are not read:
    /// a path is listed whether or not the file it names exists.
    pub fn external_paths(&self) -> impl Iterator<Item = &DocumentPath> {
        let mut paths = std::collections::BTreeSet::new();
        for item in &self.items {
            item.add_paths(&mut paths);
        }
        paths.into_iter()
    }

    /// The item a reference points at, with `alias`es followed.
    ///
    /// Every reference already carries the document it names: a name in
    /// this document holds this document's path, and one in another
    /// document holds that document's path joined at parse. So the walk asks
    /// by [`ItemName`] alone, in `workspace`, whichever document the name is
    /// in.
    ///
    /// An alias whose chain comes back to a name it has already followed is
    /// a [`ReferenceCycle`](DocumentError::ReferenceCycle).
    ///
    /// The reference is asked in `workspace`, which holds the documents by
    /// path: a name is looked up in the document its own path names, with no
    /// other path to pass.
    pub(crate) fn find<'a>(
        item: &ItemName,
        reference: &ItemRef,
        workspace: &'a crate::tmp::Workspace,
    ) -> Result<&'a Item, DocumentError> {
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
            let found = workspace.get_item(&cursor);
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
}

impl nojson::DisplayJson for Document {
    fn fmt(&self, f: &mut nojson::JsonFormatter<'_, '_>) -> std::fmt::Result {
        f.array(|f| {
            f.element(nojson::object(|f| f.member("utul", crate::FORMAT_VERSION)))?;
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
