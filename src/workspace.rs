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

    /// Puts `document` at `path` in place of the document there, or leaves
    /// the workspace as it was.
    ///
    /// A path the workspace holds no document at is refused: `update` stands
    /// a document in for another, and adding is what [`add`](Self::add) is
    /// for.
    ///
    /// The new document is checked first, against the workspace with the old
    /// one taken out. Then every document that reaches `path` -- directly or
    /// through others -- is checked again, since it was checked against the
    /// old document. Nothing else is looked at: a document that does not
    /// reach `path` sees nothing new.
    pub fn update(&mut self, path: DocumentPath, document: Document) -> Result<(), DocumentError> {
        let old = self
            .documents
            .remove(&path)
            .ok_or_else(|| DocumentError::NotFound { path: path.clone() })?;

        let check = (|| {
            document.check(self)?;
            self.documents.insert(path.clone(), document);
            let reached = self.reaches(&path);
            for path in reached {
                self.documents[&path].check(self)?;
            }
            Ok(())
        })();

        if check.is_err() {
            self.documents.remove(&path);
            self.documents.insert(path, old);
        }
        check
    }

    /// The paths of the documents that reach `path`, directly or through
    /// others.
    ///
    /// The walk goes backwards: a document reaches `path` when a path it
    /// names reaches it, or is it. Every path is listed once.
    fn reaches(&self, path: &DocumentPath) -> Vec<DocumentPath> {
        let mut reached = std::collections::BTreeSet::new();
        let mut stack = vec![path.clone()];
        while let Some(path) = stack.pop() {
            for (candidate, document) in &self.documents {
                if document.external_paths().any(|named| *named == path)
                    && reached.insert(candidate.clone())
                {
                    stack.push(candidate.clone());
                }
            }
        }
        reached.into_iter().collect()
    }

    /// The document added at `path`, if there is one.
    pub fn get(&self, path: &DocumentPath) -> Option<&Document> {
        self.documents.get(path)
    }
}
