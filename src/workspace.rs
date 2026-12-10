//! The documents one document is used with.

use std::collections::BTreeMap;

use crate::DocumentPath;
use crate::document::{Document, DocumentError};

/// The documents one document is used with, held by path.
///
/// A document is added after the documents it names, and every path it names
/// is in the workspace when it is added. What is checked across the
/// documents -- that every name is defined, that no document reaches itself,
/// that sizes and lengths agree -- is not yet written.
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
    /// The paths the document names that are not in the workspace yet are
    /// refused together, so that a caller reads them and adds them before it
    /// tries again. Every one of them is named at once.
    pub fn add(&mut self, path: DocumentPath, document: Document) -> Result<(), DocumentError> {
        if self.documents.contains_key(&path) {
            return Err(DocumentError::DuplicatePath { path });
        }
        let missing: Vec<DocumentPath> = document
            .external_paths()
            .filter(|external| !self.documents.contains_key(*external))
            .cloned()
            .collect();
        if !missing.is_empty() {
            return Err(DocumentError::Missing { paths: missing });
        }
        self.documents.insert(path, document);
        Ok(())
    }

    /// The document added at `path`, if there is one.
    pub fn get(&self, path: &DocumentPath) -> Option<&Document> {
        self.documents.get(path)
    }
}
