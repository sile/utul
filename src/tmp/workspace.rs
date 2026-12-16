//! The documents one document is used with.

use std::collections::BTreeSet;

use crate::tmp::{Document, DocumentPath, Item, ItemName};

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

    /// The item `name` names, in the document the name's own path points
    /// at, if there is one.
    ///
    /// The name says which document to look in; no path is passed beside
    /// it.
    pub fn get_item<'a>(&'a self, name: &ItemName) -> Option<&'a Item> {
        self.get(name.path())
            .and_then(|document| document.get_item(name))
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
