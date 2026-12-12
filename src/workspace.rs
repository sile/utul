//! The documents one document is used with.

use std::collections::{BTreeMap, BTreeSet};

use crate::DocumentPath;
use crate::Item;
use crate::ItemName;
use crate::ItemRef;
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
        if !self.documents.contains_key(&path) {
            return Err(DocumentError::NotFound { path });
        }
        self.replace_checked(&path, document)
    }

    /// Puts `item` in the document at `path` as the last item of it, or
    /// leaves the workspace as it was.
    ///
    /// A path the workspace holds no document at is refused, as is a name the
    /// document already has an item under: one document has one item per
    /// name, and taking the place of an item is what
    /// [`update_item`](Self::update_item) is for.
    ///
    /// The document with the item added is checked like a replacement: every
    /// name it uses must be there, and every document that reaches `path` is
    /// checked again.
    pub fn add_item(&mut self, path: &DocumentPath, item: Item) -> Result<(), DocumentError> {
        let found = self.documents.get(path);
        let document = found.ok_or_else(|| DocumentError::NotFound { path: path.clone() })?;
        let with = document.with_item(item)?;
        self.replace_checked(path, with)
    }

    /// Puts `item` in place of the item of the document at `path` that is
    /// written under the same name, or leaves the workspace as it was.
    ///
    /// A path the workspace holds no document at is refused, as is a name the
    /// document has no item under: `update_item` updates, and adding is what
    /// [`add_item`](Self::add_item) is for.
    ///
    /// The name is what finds the item, so an item under a name the document
    /// does not have is not a rename: an item given another name is what
    /// `remove_item` and `add_item` make together, which refuses while
    /// anything still names the old one.
    ///
    /// The document with the item written in is checked like a replacement:
    /// every name it uses must be there, and every document that reaches
    /// `path` is checked again.
    pub fn update_item(&mut self, path: &DocumentPath, item: Item) -> Result<(), DocumentError> {
        let found = self.documents.get(path);
        let document = found.ok_or_else(|| DocumentError::NotFound { path: path.clone() })?;
        let with = document.replacing_item(item)?;
        self.replace_checked(path, with)
    }

    /// Takes the item named `name` out of the document at `path`, or leaves
    /// the workspace as it was.
    ///
    /// A path the workspace holds no document at is refused, as is a name the
    /// document has no item under. An item that another item names is refused
    /// too, whichever document the naming item is in: taking it out would
    /// leave a name undefined in a workspace that held before the call.
    ///
    /// What is put in its place is the document without that item, checked
    /// like a replacement: against the workspace with it in place, and every
    /// document that reaches `path` checked again.
    pub fn remove_item(
        &mut self,
        path: &DocumentPath,
        name: &ItemName,
    ) -> Result<(), DocumentError> {
        let found = self.documents.get(path);
        let document = found.ok_or_else(|| DocumentError::NotFound { path: path.clone() })?;
        let without = document.without_item(name)?;
        if let Some((item, reference)) = self.naming_item(path, name) {
            return Err(DocumentError::ItemReferenced {
                name: name.clone(),
                item,
                reference,
            });
        }
        self.replace_checked(path, without)
    }

    /// The document added at `path`, if there is one.
    pub fn get(&self, path: &DocumentPath) -> Option<&Document> {
        self.documents.get(path)
    }

    /// The size of the picture `name` of the document at `path` and how long
    /// one turn of it takes, or `None` if there is no such picture.
    ///
    /// There is no picture when the workspace holds no document at `path`,
    /// when the document has no item under `name`, and when the item is a
    /// `palette` or a `rendering`, which are not pictures.
    ///
    /// Every item named along the way must be there: call this on a
    /// workspace that holds the documents they are in.
    pub fn get_picture_info(
        &self,
        path: &DocumentPath,
        name: &ItemName,
    ) -> Option<crate::PictureInfo> {
        let document = self.documents.get(path)?;
        let reference = crate::ItemRef::Local(name.clone());
        document.picture_info(&reference, self).ok().flatten()
    }

    /// Puts `document` at `path` in place of the document there, checking it
    /// and every document that reaches `path` first, and putting the old one
    /// back if anything is refused.
    ///
    /// The path must be one the workspace holds a document at.
    fn replace_checked(
        &mut self,
        path: &DocumentPath,
        document: Document,
    ) -> Result<(), DocumentError> {
        let old = self.documents.remove(path).expect("the path was checked");
        let check = (|| {
            document.check(self)?;
            self.documents.insert(path.clone(), document);
            for reached in self.reaches(path) {
                self.documents[&reached].check(self)?;
            }
            Ok(())
        })();

        if check.is_err() {
            self.documents.remove(path);
            self.documents.insert(path.clone(), old);
        }
        check
    }

    /// The item that names `name` in the document at `path` or in a document
    /// that reaches it, with the reference it makes, if there is one.
    ///
    /// The item asked for is in `path`, which only the document there and the
    /// documents that reach it can name: a document further away writes the
    /// path of another document to name it, never `path` itself. An `alias` is
    /// not followed here -- a chain of them that comes back to the item is a
    /// cycle, refused when the document is checked.
    fn naming_item(&self, path: &DocumentPath, name: &ItemName) -> Option<(ItemName, ItemRef)> {
        let mut seen = BTreeSet::new();
        let mut stack = vec![path.clone()];
        seen.insert(path.clone());
        while let Some(holder) = stack.pop() {
            for item in self.documents[&holder].items() {
                for (reference, _) in item.references() {
                    // A reference without a path names an item of the
                    // document it is written in, so only `path` itself can
                    // name the item.
                    let names_it = match reference.path() {
                        None => holder == *path && reference.name() == name,
                        Some(named) => *named == *path,
                    };
                    if names_it {
                        return Some((item.name().clone(), reference.clone()));
                    }
                }
            }
            for candidate in self.documents.keys() {
                if seen.insert(candidate.clone())
                    && self.documents[candidate]
                        .external_paths()
                        .any(|p| *p == holder)
                {
                    stack.push(candidate.clone());
                }
            }
        }
        None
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
            for (candidate, document) in &self.documents {
                if document.external_paths().any(|named| *named == reached_at)
                    && reached.insert(candidate.clone())
                {
                    stack.push(candidate.clone());
                }
            }
        }
        reached.remove(path);
        reached.into_iter().collect()
    }
}
