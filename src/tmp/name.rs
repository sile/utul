//! Names an item is written under.

use crate::DocumentPath;

/// The name an item is written under, in the document it is written in.
///
/// A name does not contain `@`; `@` separates a reference from the document
/// it points into, and an item is never defined with one.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ItemName {
    path: DocumentPath,
    local_name: String,
}

impl ItemName {
    /// Makes a name in the document at `path`, or returns `None` if
    /// `local_name` contains `@`.
    pub fn new<S>(path: DocumentPath, local_name: S) -> Option<Self>
    where
        S: Into<String>,
    {
        let local_name = local_name.into();
        if local_name.contains('@') {
            None
        } else {
            Some(Self { path, local_name })
        }
    }

    /// The document the item is written in.
    pub fn path(&self) -> &DocumentPath {
        &self.path
    }

    /// The name the item is written under, in its document.
    pub fn local_name(&self) -> &str {
        &self.local_name
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn name_keeps_its_document_and_local_name() {
        let path = DocumentPath::new("shared.json").unwrap();
        let name = ItemName::new(path.clone(), "red").unwrap();
        assert_eq!(name.path(), &path);
        assert_eq!(name.local_name(), "red");
    }

    #[test]
    fn a_local_name_with_at_is_refused() {
        let path = DocumentPath::new("a.json").unwrap();
        assert_eq!(ItemName::new(path, "red@shared.json"), None);
    }

    #[test]
    fn names_are_equal_when_their_document_and_local_name_are() {
        let shared = DocumentPath::new("shared.json").unwrap();
        let other = DocumentPath::new("other.json").unwrap();
        let red = ItemName::new(shared.clone(), "red").unwrap();
        assert_eq!(red, ItemName::new(shared.clone(), "red").unwrap());
        assert_ne!(red, ItemName::new(shared.clone(), "blue").unwrap());
        assert_ne!(red, ItemName::new(other, "red").unwrap());
    }
}
