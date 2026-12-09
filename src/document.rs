//! One document: the text of one file, and the items in it.

use crate::Item;

/// Why a document could not be read.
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
}

impl std::fmt::Display for DocumentError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Json(error) => write!(f, "{error}"),
            Self::DuplicateName { name } => {
                write!(f, "`{}` is the name of two items", name.as_str())
            }
        }
    }
}

impl std::error::Error for DocumentError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Json(error) => Some(error),
            Self::DuplicateName { .. } => None,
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
