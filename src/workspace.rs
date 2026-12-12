//! The documents one document is used with.

use std::collections::BTreeMap;

use crate::DocumentPath;
use crate::document::{Document, DocumentError};

/// The documents one document is used with, held by path.
///
/// A document is added after the documents it names, and every path it names
/// is in the workspace when it is added. A document is checked against the
/// workspace before it is added, so that a document the workspace holds
/// always names items that are there.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Workspace {
    documents: BTreeMap<DocumentPath, Document>,
}

impl Workspace {
    /// Makes an empty workspace.
    pub fn new() -> Self {
        Self::default()
    }

    /// Adds `document` at `path`, or leaves the workspace as it was.
    ///
    /// A path that is already in the workspace is refused: a path names one
    /// document, and adding it twice is a mistake in the caller.
    ///
    /// The document is checked against the workspace before it is added
    /// (see [`Document::check`]): the paths it names that are not in the
    /// workspace yet are named together, so that a caller reads them and
    /// adds them before it tries again, and a document that names an item no
    /// document has, or names an item of a kind it may not name, is refused
    /// the same way.
    pub fn add(&mut self, path: DocumentPath, document: Document) -> Result<(), DocumentError> {
        if self.documents.contains_key(&path) {
            return Err(DocumentError::DuplicatePath { path });
        }
        document.check(self)?;
        self.documents.insert(path, document);
        Ok(())
    }

    /// The document added at `path`, if there is one.
    pub fn get(&self, path: &DocumentPath) -> Option<&Document> {
        self.documents.get(path)
    }
}
