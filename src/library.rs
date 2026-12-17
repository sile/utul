//! The documents one document is used with.

use std::collections::BTreeSet;

use crate::document::DocumentError;
use crate::Document;
use crate::DocumentPath;
use crate::Item;
use crate::ItemName;

/// The documents one document is used with.
///
/// A document is added after the documents it names, and every path it names
/// is in the workspace when it is added.
///
/// A document holds its own path, so the workspace keeps no path beside it:
/// a document is found by the path it holds itself.
///
/// An item of the workspace is asked for by [`ItemName`] alone: a name
/// carries the document it is written in, so a question about an item says
/// which document to look in by the name itself.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Workspace {
    documents: Vec<Document>,
}

impl Workspace {
    /// Makes an empty workspace.
    pub fn new() -> Self {
        Self::default()
    }

    /// The document added at `path`, if there is one.
    pub fn get(&self, path: &DocumentPath) -> Option<&Document> {
        self.documents.iter().find(|document| document.path() == path)
    }

    /// Adds `document` at the path it holds itself, or leaves the workspace
    /// as it was.
    ///
    /// The document is checked against the workspace before it is added:
    /// the paths it names that are not in the workspace yet are named
    /// together, so that a caller reads them and adds them before it tries
    /// again. A path already in the workspace is refused: a path names one
    /// document, and adding it twice is a mistake in the caller.
    pub fn add(&mut self, document: Document) -> Result<(), DocumentError> {
        if self.get(document.path()).is_some() {
            return Err(DocumentError::DuplicatePath {
                path: document.path().clone(),
            });
        }
        // The document is put in while it is checked, so that the names it
        // writes in itself resolve; on failure it is taken out again.
        self.documents.push(document);
        let at = self.documents.len() - 1;
        let check = self.documents[at].check(self);
        if check.is_err() {
            self.documents.pop();
        }
        check
    }

    /// Puts `document` in place of the document at the path it holds itself,
    /// or leaves the workspace as it was.
    ///
    /// The new document is checked first, against the workspace with the old
    /// one taken out. Then every document that reaches `path` is checked
    /// again, since it was checked against the old document.
    pub fn update(&mut self, document: Document) -> Result<(), DocumentError> {
        let path = document.path().clone();
        if self.get(&path).is_none() {
            return Err(DocumentError::NotFound { path });
        }
        let at = self
            .documents
            .iter()
            .position(|held| held.path() == &path)
            .expect("the document was found");
        let old = std::mem::replace(&mut self.documents[at], document);
        let check = (|| {
            self.documents[at].check(self)?;
            for reached in self.reaches(&path) {
                self.get(&reached)
                    .expect("a reaching document is in the workspace")
                    .check(self)?;
            }
            Ok(())
        })();
        if check.is_err() {
            self.documents[at] = old;
        }
        check
    }

    /// The item `name` names, in the document the name's own path points
    /// at, if there is one.
    ///
    /// The name says which document to look in; no path is passed beside
    /// it.
    pub fn get_item<'a>(&'a self, name: &ItemName) -> Option<&'a Item> {
        self.get(name.path())
            .and_then(|document| document.get_item(name))
    }

    /// The size of the picture `name` names and how long one turn of it
    /// takes, or `None` if there is no such picture.
    ///
    /// There is no picture when the workspace holds no document at the
    /// path `name` carries, when the document has no item under the name,
    /// and when the item is a `palette` or a `rendering`, which are not
    /// pictures.
    ///
    /// Every item named along the way must be there: call this on a
    /// workspace that holds the documents they are in.
    pub fn get_picture_info(&self, name: &ItemName) -> Option<crate::PictureInfo> {
        let item = self.get_item(name)?;
        Document::measure_item(item, self).ok().flatten()
    }

    /// The paths of the documents that reach `path`, directly or through
    /// others.
    ///
    /// The walk goes backwards: a document reaches `path` when a path it
    /// names reaches it, or is it. Every path is listed once, and `path`
    /// itself is not listed.
    fn reaches(&self, path: &DocumentPath) -> Vec<DocumentPath> {
        let mut reached = BTreeSet::new();
        let mut stack = vec![path.clone()];
        while let Some(reached_at) = stack.pop() {
            for document in &self.documents {
                if document.external_paths().any(|named| *named == reached_at)
                    && reached.insert(document.path().clone())
                {
                    stack.push(document.path().clone());
                }
            }
        }
        reached.remove(path);
        reached.into_iter().collect()
    }
}
