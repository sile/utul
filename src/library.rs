//! The documents one document is used with.

use alloc::collections::BTreeSet;
use alloc::vec;
use alloc::vec::Vec;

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
        let old = core::mem::replace(&mut self.documents[at], document);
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

    /// The item `name` names, with every `alias` followed.
    ///
    /// The name says which document to look in, as `get_item` does; the
    /// name is looked up as it is written and the chain is followed to the
    /// item at its end. `None` when a name along the way is not in the
    /// library, or when the chain comes back to a name it has already
    /// followed: `Document::check` refuses such a cycle, so no document
    /// that entered the library holds one, and a chain that does cycle ends
    /// at no item.
    ///
    /// [`Library::get_item`] looks a name up as it is given and does not
    /// follow an alias; this follows every alias from `name` to the item at
    /// its end.
    pub fn resolve_item(&self, name: &ItemName) -> Option<&Item> {
        let mut name = name;
        let mut followed = alloc::collections::BTreeSet::new();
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
        self.resolve_item(reference.name())
    }

    /// Draws `rendering` at `tick` into a frame of its picture's size.
    ///
    /// The turn is counted by the caller: a tick outside `0..duration` is
    /// `DocumentError::TickPastEnd`, and the crate never counts a turn around
    /// by itself. A picture of length 0 has no tick inside it, so every tick
    /// is past the end.
    ///
    /// Every reference `rendering` makes is resolved here, not taken to
    /// have been checked when the document was taken: `rendering` is a
    /// `&Rendering` the caller holds, and a copy it changed may name what
    /// no document has, or something that is not a picture. The failures
    /// are `DocumentError`s: a name that is not there, a cycle, or a
    /// reference that ends at the wrong kind of item.
    pub fn draw(
        &self,
        rendering: &crate::Rendering,
        tick: crate::Ticks,
    ) -> Result<crate::Frame, DocumentError> {
        // `rendering` may be a copy the caller changed, so what it names is
        // found here and not taken to have been found when the document was
        // taken: `Document::find` says which name is missing, or what a
        // cycle is, when the walk runs into it.
        let item = Document::find(&rendering.name, &rendering.item, self)?;
        let Some(info) = Document::measure_item(item, self)? else {
            return Err(DocumentError::WrongReferentKind {
                item: rendering.name.clone(),
                reference: rendering.item.clone(),
                expected: crate::ReferentKind::Picture,
                actual: item.kind(),
            });
        };
        let duration = info.duration;
        if tick >= duration {
            return Err(DocumentError::TickPastEnd {
                item: item.name().clone(),
                tick,
                duration,
            });
        }
        let mut palettes: Vec<&crate::Palette> = Vec::new();
        for reference in &rendering.palettes {
            let found = Document::find(&rendering.name, reference, self)?;
            match found {
                Item::Palette(palette) => palettes.push(palette),
                other => {
                    return Err(DocumentError::WrongReferentKind {
                        item: rendering.name.clone(),
                        reference: reference.clone(),
                        expected: crate::ReferentKind::Palette,
                        actual: other.kind(),
                    });
                }
            }
        }
        let mut ctx = crate::item::DrawContext::new(self, tick, &palettes);
        let frame = match item.draw(&mut ctx) {
            Some(frame) => frame,
            // The only picture that draws nothing at an inside tick is one
            // `item.draw` refuses; `tick < duration` rules that out.
            None => unreachable!("a picture whose tick is inside its length draws a frame"),
        };
        Ok(frame)
    }

    /// The size of the picture `name` names and how long one turn of it
    /// takes, with every `alias` followed, or `None` if there is no such
    /// picture.
    ///
    /// There is no picture when the library holds no document at the
    /// path `name` carries, when the document has no item under the name,
    /// and when the item is a `palette` or a `rendering`, which are not
    /// pictures.
    ///
    /// Every item named along the way must be there: call this on a
    /// library that holds the documents they are in.
    ///
    /// The name says which document to look in, as `get_item` does; what
    /// it names is measured after any alias is followed to it: an alias
    /// that ends at a picture gives that picture's answer.
    pub fn resolve_picture_info(&self, name: &ItemName) -> Option<crate::PictureInfo> {
        let item = self.resolve_item(name)?;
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
    use alloc::{format, string::String};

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
    fn resolve_picture_info_follows_an_alias() {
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
                .resolve_picture_info(&item_name("main.json", "cat"))
                .is_some()
        );
        assert_eq!(
            library.resolve_picture_info(&item_name("main.json", "puss")),
            library.resolve_picture_info(&item_name("main.json", "cat"))
        );
    }

    #[test]
    fn resolve_item_names_the_item_the_name_names() {
        let mut library = Library::new();
        library
            .add(document("pets.json", &sprite("cat")))
            .expect("the document refers to nothing");

        let resolved = library
            .resolve_item(&item_name("pets.json", "cat"))
            .expect("`cat` is there");

        assert_eq!(resolved.name(), &item_name("pets.json", "cat"));
    }

    #[test]
    fn resolve_item_follows_a_chain_of_aliases_to_its_end() {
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
            .resolve_item(&item_name("main.json", "kitty"))
            .expect("`kitty` stands for `cat`");

        assert_eq!(resolved.name(), &item_name("main.json", "cat"));
    }

    #[test]
    fn resolve_item_answers_none_for_a_name_the_library_does_not_hold() {
        let mut library = Library::new();
        library
            .add(document("pets.json", &sprite("cat")))
            .expect("the document refers to nothing");

        assert_eq!(library.resolve_item(&item_name("pets.json", "dog")), None);
        assert_eq!(library.resolve_item(&item_name("wild.json", "cat")), None);
    }

    #[test]
    fn get_item_does_not_follow_an_alias() {
        let mut library = Library::new();
        library
            .add(document(
                "main.json",
                r#"{"type":"sprite","name":"cat","pixels":["⬛"]},
                    {"type":"alias","name":"puss","item":"cat"}"#,
            ))
            .expect("the alias names `cat`");

        assert_eq!(
            library
                .get_item(&item_name("main.json", "puss"))
                .map(|item| item.kind()),
            Some(crate::ItemKind::Alias)
        );
    }

    #[test]
    fn resolve_item_follows_an_alias_to_a_rendering() {
        let mut library = Library::new();
        library
            .add(document(
                "main.json",
                r#"{"type":"sprite","name":"cat","pixels":["⬛"]},
                    {"type":"rendering","name":"alt","item":"cat"},
                    {"type":"alias","name":"main","item":"alt"}"#,
            ))
            .expect("the alias names `alt`");

        let rendering = library
            .resolve_item(&item_name("main.json", "main"))
            .and_then(|item| item.as_rendering())
            .expect("`main` names the rendering `alt`");

        assert_eq!(rendering.name.local_name(), "alt");
    }

    #[test]
    fn as_rendering_answers_none_for_anything_that_is_not_a_rendering() {
        let mut library = Library::new();
        library
            .add(document(
                "main.json",
                r#"{"type":"sprite","name":"cat","pixels":["⬛"]},
                    {"type":"rendering","name":"main","item":"cat"},
                    {"type":"alias","name":"also","item":"main"}"#,
            ))
            .expect("the alias names `main`");

        let rendering = |name: &str| {
            library
                .resolve_item(&item_name("main.json", name))
                .and_then(|item| item.as_rendering())
        };
        assert!(rendering("main").is_some());
        assert!(rendering("also").is_some());
        assert_eq!(rendering("cat"), None);
        assert_eq!(rendering("dog"), None);
    }

    #[test]
    fn as_rendering_answers_the_rendering_it_names() {
        let mut library = Library::new();
        library
            .add(document(
                "main.json",
                r#"{"type":"sprite","name":"cat","pixels":["⬛"]},
                    {"type":"rendering","name":"main","item":"cat"}"#,
            ))
            .expect("the rendering names `cat`");

        let rendering = library
            .resolve_item(&item_name("main.json", "main"))
            .and_then(|item| item.as_rendering())
            .expect("the rendering is there");

        assert_eq!(rendering.name.local_name(), "main");
    }

    #[test]
    fn draw_paints_a_sprite_with_its_palettes() {
        let mut library = Library::new();
        library
            .add(document(
                "main.json",
                r##"{"type":"sprite","name":"cat","pixels":["⬛⬜"]},
                    {"type":"palette","name":"colors",
                     "colors":[{"ink":"#ff0000","blank":"#0000ff"}]},
                    {"type":"rendering","name":"main","item":"cat",
                     "palettes":["colors"]}"##,
            ))
            .expect("the rendering names `cat` and `colors`");
        let rendering = library
            .resolve_item(&item_name("main.json", "main"))
            .and_then(|item| item.as_rendering())
            .expect("the rendering is there");

        let frame = library
            .draw(rendering, crate::Ticks::new(0))
            .expect("tick 0 is inside the length");

        assert_eq!((frame.width, frame.height), (2, 1));
        assert_eq!(
            frame.pixels,
            vec![
                crate::Rgba {
                    r: 0xff,
                    g: 0,
                    b: 0,
                    a: 0xff
                },
                crate::Rgba {
                    r: 0,
                    g: 0,
                    b: 0xff,
                    a: 0xff
                },
            ]
        );
    }

    #[test]
    fn draw_refuses_a_rendering_changed_to_name_no_picture() {
        let mut library = Library::new();
        library
            .add(document(
                "main.json",
                r#"{"type":"sprite","name":"cat","pixels":["⬛"]},
                    {"type":"rendering","name":"main","item":"cat"}"#,
            ))
            .expect("the rendering names `cat`");
        let mut changed = library
            .resolve_item(&item_name("main.json", "main"))
            .and_then(|item| item.as_rendering())
            .expect("the rendering is there")
            .clone();
        changed.item = reference("main.json", "dog");

        let error = library
            .draw(&changed, crate::Ticks::new(0))
            .expect_err("`dog` is nowhere");

        assert!(
            matches!(
                &error,
                DocumentError::UnresolvedReference { item, reference }
                    if *item == item_name("main.json", "main")
                        && *reference == self::reference("main.json", "dog")
            ),
            "`dog` is unresolved: {error}"
        );
    }

    #[test]
    fn draw_refuses_a_rendering_changed_to_name_a_non_picture() {
        let mut library = Library::new();
        library
            .add(document(
                "main.json",
                r##"{"type":"sprite","name":"cat","pixels":["⬛"]},
                    {"type":"palette","name":"colors",
                     "colors":[{"ink":"#ff0000"}]},
                    {"type":"rendering","name":"main","item":"cat"}"##,
            ))
            .expect("the rendering names `cat`");
        let mut changed = library
            .resolve_item(&item_name("main.json", "main"))
            .and_then(|item| item.as_rendering())
            .expect("the rendering is there")
            .clone();
        changed.item = reference("main.json", "colors");

        let error = library
            .draw(&changed, crate::Ticks::new(0))
            .expect_err("a palette is not a picture");

        assert!(
            matches!(
                &error,
                DocumentError::WrongReferentKind { item, reference, expected, actual }
                    if *item == item_name("main.json", "main")
                        && *reference == self::reference("main.json", "colors")
                        && *expected == crate::ReferentKind::Picture
                        && *actual == crate::ItemKind::Palette
            ),
            "a palette is not a picture: {error}"
        );
    }

    #[test]
    fn draw_refuses_a_rendering_changed_to_name_a_non_palette() {
        let mut library = Library::new();
        library
            .add(document(
                "main.json",
                r#"{"type":"sprite","name":"cat","pixels":["⬛"]},
                    {"type":"rendering","name":"main","item":"cat"}"#,
            ))
            .expect("the rendering names `cat`");
        let mut changed = library
            .resolve_item(&item_name("main.json", "main"))
            .and_then(|item| item.as_rendering())
            .expect("the rendering is there")
            .clone();
        changed.palettes = vec![reference("main.json", "cat")];

        let error = library
            .draw(&changed, crate::Ticks::new(0))
            .expect_err("a sprite is not a palette");

        assert!(
            matches!(
                &error,
                DocumentError::WrongReferentKind { item, reference, expected, actual }
                    if *item == item_name("main.json", "main")
                        && *reference == self::reference("main.json", "cat")
                        && *expected == crate::ReferentKind::Palette
                        && *actual == crate::ItemKind::Sprite
            ),
            "a sprite is not a palette: {error}"
        );
    }

    #[test]
    fn draw_refuses_a_tick_past_the_end() {
        let mut library = Library::new();
        library
            .add(document(
                "main.json",
                r#"{"type":"sprite","name":"cat","pixels":["⬛"]},
                    {"type":"rendering","name":"main","item":"cat"}"#,
            ))
            .expect("the rendering names `cat`");
        let rendering = library
            .resolve_item(&item_name("main.json", "main"))
            .and_then(|item| item.as_rendering())
            .expect("the rendering is there");

        let error = library
            .draw(rendering, crate::Ticks::new(1))
            .expect_err("a sprite lasts one tick");

        assert!(
            matches!(
                &error,
                DocumentError::TickPastEnd {
                    item,
                    tick,
                    duration,
                } if *item == item_name("main.json", "cat")
                    && *tick == crate::Ticks::new(1)
                    && *duration == crate::Ticks::new(1)
            ),
            "the tick is past the end: {error}"
        );
    }
}
