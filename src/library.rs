//! The documents one document is used with.

use std::collections::BTreeSet;

use crate::Document;
use crate::DocumentPath;
use crate::Item;
use crate::ItemName;
use crate::ItemRef;
use crate::document::DocumentError;

/// The documents one document is used with.
///
/// A document is added after the documents it names, and every path it names
/// is in the library when it is added.
///
/// A document holds its own path, so the library keeps no path beside it:
/// a document is found by the path it holds itself.
///
/// An item of the library is asked for by [`ItemName`] alone: a name
/// carries the document it is written in, so a question about an item says
/// which document to look in by the name itself.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Library {
    documents: Vec<Document>,
}

impl Library {
    /// Makes an empty library.
    pub fn new() -> Self {
        Self::default()
    }

    /// The document added at `path`, if there is one.
    pub fn get(&self, path: &DocumentPath) -> Option<&Document> {
        self.documents
            .iter()
            .find(|document| document.path() == path)
    }

    /// Adds `document` at the path it holds itself, or leaves the library
    /// as it was.
    ///
    /// The document is checked against the library before it is added:
    /// the paths it names that are not in the library yet are named
    /// together, so that a caller reads them and adds them before it tries
    /// again. A path already in the library is refused: a path names one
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
    /// or leaves the library as it was.
    ///
    /// The new document is checked first, against the library with the old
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
                    .expect("a reaching document is in the library")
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

    /// The item `reference` resolves to, with every `alias` followed, or
    /// `None` when a name along the way is not in the library.
    ///
    /// The library is the one place a written reference becomes the item it
    /// names: the answer is looked up each time it is asked, with no index
    /// kept from a name to its target. A chain that goes back to a name
    /// already followed is not followed again: `Document::check` refuses
    /// such a cycle, so no document that entered the library holds one. A
    /// chain that does cycle ends at no item, so it gets `None`.
    ///
    /// [`Library::get_item`] looks a name up as it is given and does not
    /// follow an alias; this follows every alias from a reference as it is
    /// written to the item at its end.
    pub(crate) fn resolve<'a>(&'a self, reference: &ItemRef) -> Option<&'a Item> {
        let mut name = reference.name();
        let mut followed = std::collections::BTreeSet::new();
        loop {
            if !followed.insert(name.clone()) {
                return None;
            }
            match self.get_item(name)? {
                Item::Alias(alias) => name = alias.item.name(),
                item => return Some(item),
            }
        }
    }

    /// The rendering `name` names, or `None` if the library holds no
    /// rendering under the name.
    ///
    /// The name says which document to look in, as `get_item` does; an
    /// `alias` is not followed.
    pub fn get_rendering(&self, name: &ItemName) -> Option<&crate::Rendering> {
        match self.get_item(name)? {
            Item::Rendering(rendering) => Some(rendering),
            _ => None,
        }
    }

    /// The size of the picture `name` names and how long one turn of it
    /// takes, or `None` if there is no such picture.
    ///
    /// There is no picture when the library holds no document at the
    /// path `name` carries, when the document has no item under the name,
    /// and when the item is a `palette` or a `rendering`, which are not
    /// pictures.
    ///
    /// Every item named along the way must be there: call this on a
    /// library that holds the documents they are in.
    ///
    /// An `alias` is not a picture: the name is looked up as it is given,
    /// and what an alias stands for is not measured. The references that an
    /// alias may stand for are resolved first, as `Document::check` does.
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

#[cfg(test)]
mod tests {
    use super::*;

    const HEADER: &str = r#"{"utul":"0.1"}"#;

    fn with_header(items: &str) -> String {
        format!("[{HEADER},{items}]")
    }

    fn sprite(name: &str) -> String {
        format!(r#"{{"type":"sprite","name":"{name}","pixels":["⬛⬜"]}}"#)
    }

    fn document(at: &str, items: &str) -> Document {
        Document::parse(path(at), &with_header(items)).expect("the document is valid")
    }

    fn path(path: &str) -> DocumentPath {
        DocumentPath::new(path).expect("the path is relative")
    }

    fn item_name(at: &str, local_name: &str) -> ItemName {
        ItemName::new(path(at), local_name).expect("the test name has no `@`")
    }

    fn reference(at: &str, local_name: &str) -> ItemRef {
        ItemRef::new(item_name(at, local_name))
    }

    #[test]
    fn resolve_names_the_item_a_reference_names() {
        let mut library = Library::new();
        library
            .add(document("pets.json", &sprite("cat")))
            .expect("the document refers to nothing");

        let resolved = library
            .resolve(&reference("pets.json", "cat"))
            .expect("`cat` is there");

        assert_eq!(resolved.name(), &item_name("pets.json", "cat"));
    }

    #[test]
    fn resolve_follows_an_alias_to_the_item_it_stands_for() {
        let mut library = Library::new();
        library
            .add(document("pets.json", &sprite("cat")))
            .expect("the document refers to nothing");
        library
            .add(document(
                "main.json",
                r#"{"type":"alias","name":"puss","item":"cat@pets.json"}"#,
            ))
            .expect("`pets.json` is there");

        let resolved = library
            .resolve(&reference("main.json", "puss"))
            .expect("`puss` stands for `cat`");

        assert_eq!(resolved.name(), &item_name("pets.json", "cat"));
    }

    #[test]
    fn resolve_follows_a_chain_of_aliases_to_its_end() {
        let mut library = Library::new();
        library
            .add(document(
                "main.json",
                r#"{"type":"sprite","name":"cat","pixels":["⬛"]},
                    {"type":"alias","name":"puss","item":"cat"},
                    {"type":"alias","name":"kitty","item":"puss"}"#,
            ))
            .expect("the aliases name `cat`");

        let resolved = library
            .resolve(&reference("main.json", "kitty"))
            .expect("`kitty` stands for `cat`");

        assert_eq!(resolved.name(), &item_name("main.json", "cat"));
    }

    #[test]
    fn resolve_answers_none_for_a_name_the_library_does_not_hold() {
        let mut library = Library::new();
        library
            .add(document("pets.json", &sprite("cat")))
            .expect("the document refers to nothing");

        assert_eq!(library.resolve(&reference("pets.json", "dog")), None);
        assert_eq!(library.resolve(&reference("wild.json", "cat")), None);
    }

    #[test]
    fn get_picture_info_does_not_follow_an_alias() {
        let mut library = Library::new();
        library
            .add(document(
                "main.json",
                r#"{"type":"sprite","name":"cat","pixels":["⬛"]},
                    {"type":"alias","name":"puss","item":"cat"}"#,
            ))
            .expect("the alias names `cat`");

        assert!(
            library
                .get_picture_info(&item_name("main.json", "cat"))
                .is_some()
        );
        assert_eq!(
            library.get_picture_info(&item_name("main.json", "puss")),
            None
        );
    }

    #[test]
    fn get_rendering_answers_the_rendering_it_names() {
        let mut library = Library::new();
        library
            .add(document(
                "main.json",
                r#"{"type":"sprite","name":"cat","pixels":["⬛"]},
                    {"type":"rendering","name":"main","item":"cat"}"#,
            ))
            .expect("the rendering names `cat`");

        let rendering = library
            .get_rendering(&item_name("main.json", "main"))
            .expect("the rendering is there");

        assert_eq!(rendering.name.local_name(), "main");
    }

    #[test]
    fn get_rendering_answers_none_for_anything_that_is_not_a_rendering() {
        let mut library = Library::new();
        library
            .add(document(
                "main.json",
                r#"{"type":"sprite","name":"cat","pixels":["⬛"]},
                    {"type":"rendering","name":"main","item":"cat"},
                    {"type":"alias","name":"also","item":"main"}"#,
            ))
            .expect("the alias names `main`");

        assert_eq!(library.get_rendering(&item_name("main.json", "cat")), None);
        assert_eq!(library.get_rendering(&item_name("main.json", "also")), None);
        assert_eq!(library.get_rendering(&item_name("main.json", "dog")), None);
        assert_eq!(
            library.get_rendering(&item_name("other.json", "main")),
            None
        );
    }
}
