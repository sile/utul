//! One document: the text of one file, and the items in it.

use crate::Item;

/// Why a document could not be read.
#[derive(Debug)]
pub enum DocumentError {
    /// The text is not JSON, or a value in it breaks one of the language's
    /// rules.
    Json(nojson::JsonParseError),
}

impl std::fmt::Display for DocumentError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Json(error) => write!(f, "{error}"),
        }
    }
}

impl std::error::Error for DocumentError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Json(error) => Some(error),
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
        let items = json
            .value()
            .to_array()
            .map_err(DocumentError::Json)?
            .map(Item::try_from)
            .collect::<Result<Vec<_>, _>>()
            .map_err(DocumentError::Json)?;
        Ok(Self { items })
    }

    /// The items of the document, in the order they are written.
    pub fn items(&self) -> &[Item] {
        &self.items
    }
}
