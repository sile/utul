//! A reference to an item, in the document the reference is written in.

use crate::tmp::ItemName;

pub use crate::DocumentPath;

/// A reference to an item: the name it is known by, in the document it is
/// written in.
///
/// A reference does not say whether the item is in the document being read
/// or in another one: the [`ItemName`] already carries the document.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ItemRef(ItemName);

impl ItemRef {
    /// Makes a reference that names `name`.
    pub fn new(name: ItemName) -> Self {
        Self(name)
    }

    /// The name the reference names, in the document it is written in.
    pub fn name(&self) -> &ItemName {
        &self.0
    }

    /// The document the item is written in.
    pub fn path(&self) -> &DocumentPath {
        self.0.path()
    }

    /// Reads the reference written in the document at `path`.
    ///
    /// A reference written as `red` is a name in `path` itself; one written
    /// as `red@shared.json` names `red` in the document joined to `path`.
    pub(crate) fn from_json_value(
        path: &DocumentPath,
        value: nojson::RawJsonValue<'_, '_>,
    ) -> Result<Self, nojson::JsonParseError> {
        let text = value.to_unquoted_string_str()?;
        let (local_name, at) = match text.split_once('@') {
            None => (text.as_ref(), path.clone()),
            Some((name, written)) => {
                let written = DocumentPath::new(written).ok_or_else(|| {
                    value.invalid("a path must be relative, and must not use `.` or `..`")
                })?;
                (name, path.join(&written))
            }
        };
        let name = ItemName::new(at, local_name)
            .ok_or_else(|| value.invalid("an item name must not contain `@`"))?;
        Ok(Self::new(name))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(text: &str) -> nojson::RawJsonOwned {
        nojson::RawJsonOwned::parse(text).expect("the test text is valid JSON")
    }

    #[test]
    fn a_reference_without_at_is_a_name_in_the_same_document() {
        let json = parse(r#""red""#);
        let at = DocumentPath::new("d/e/cat.json").unwrap();

        let item = ItemRef::from_json_value(&at, json.value()).expect("`red` is a name");

        assert_eq!(item.path(), &at);
        assert_eq!(item.name().local_name(), "red");
    }

    #[test]
    fn a_reference_with_at_is_joined_to_the_writing_document() {
        let json = parse(r#""red@shared.json""#);
        let at = DocumentPath::new("d/e/bar.json").unwrap();

        let item = ItemRef::from_json_value(&at, json.value()).expect("the reference is valid");

        assert_eq!(item.path().as_str(), "d/e/shared.json");
        assert_eq!(item.name().local_name(), "red");
    }

    #[test]
    fn a_reference_with_at_at_the_root_is_joined_as_it_is() {
        let json = parse(r#""red@shared.json""#);
        let at = DocumentPath::new("bar.json").unwrap();

        let item = ItemRef::from_json_value(&at, json.value()).expect("the reference is valid");

        assert_eq!(item.path().as_str(), "shared.json");
        assert_eq!(item.name().local_name(), "red");
    }

    #[test]
    fn a_reference_is_split_at_the_first_at() {
        let json = parse(r#""cat@a/b@c.json""#);
        let at = DocumentPath::new("bar.json").unwrap();

        let item = ItemRef::from_json_value(&at, json.value()).expect("the reference is valid");

        assert_eq!(item.path().as_str(), "a/b@c.json");
        assert_eq!(item.name().local_name(), "cat");
    }

    #[test]
    fn a_reference_to_a_path_that_steps_out_is_refused() {
        let at = DocumentPath::new("bar.json").unwrap();
        for text in [
            r#""cat@/common.json""#,
            r#""cat@./a.json""#,
            r#""cat@../a.json""#,
            r#""cat@a//b.json""#,
            r#""cat@a/""#,
            r#""cat@""#,
        ] {
            let json = parse(text);
            ItemRef::from_json_value(&at, json.value()).expect_err("the path is refused");
        }
    }
}
