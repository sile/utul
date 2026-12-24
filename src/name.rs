//! Names an item or a class is written under, in the document it is
//! written in.

use alloc::string::String;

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

    /// Reads the name written as `name` in the document at `path`.
    pub(crate) fn from_json_member(
        path: &DocumentPath,
        value: nojson::RawJsonValue<'_, '_>,
    ) -> Result<Self, nojson::JsonParseError> {
        let text = value
            .to_member("name")?
            .required()?
            .to_unquoted_string_str()?;
        Self::new(path.clone(), text.as_ref())
            .ok_or_else(|| value.invalid("an item name must not contain `@`"))
    }

    /// Writes the name as the `name` member of an item.
    pub(crate) fn fmt_json_member(
        &self,
        f: &mut nojson::JsonObjectFormatter<'_, '_, '_>,
    ) -> core::fmt::Result {
        f.member("name", self.local_name())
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

impl core::fmt::Display for ItemName {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "{}@{}", self.local_name, self.path)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::string::ToString;

    fn parse(text: &str) -> nojson::RawJsonOwned {
        nojson::RawJsonOwned::parse(text).expect("the test text is valid JSON")
    }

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

    #[test]
    fn a_name_is_read_from_the_text_of_the_document_it_is_written_in() {
        let json = parse(r#"{"name": "cat"}"#);
        let at = DocumentPath::new("d/e/cat.json").unwrap();

        let name = ItemName::from_json_member(&at, json.value()).expect("`cat` has no `@`");

        assert_eq!(name.path(), &at);
        assert_eq!(name.local_name(), "cat");
    }

    #[test]
    fn a_name_written_with_at_is_not_read() {
        let json = parse(r#"{"name": "cat@other.json"}"#);
        let at = DocumentPath::new("cat.json").unwrap();

        let err =
            ItemName::from_json_member(&at, json.value()).expect_err("`cat@other.json` has an `@`");

        assert!(err.to_string().contains('@'), "{err}");
    }

    #[test]
    fn a_missing_name_is_not_read() {
        let json = parse(r#"{}"#);
        let at = DocumentPath::new("cat.json").unwrap();

        ItemName::from_json_member(&at, json.value()).expect_err("the object has no `name`");
    }

    #[test]
    fn a_name_is_written_as_the_name_member() {
        let path = DocumentPath::new("d/e/cat.json").unwrap();
        let name = ItemName::new(path, "cat").unwrap();

        let text = nojson::object(|f| name.fmt_json_member(f)).to_string();

        assert_eq!(text, "{\"name\":\"cat\"}");
    }

    #[test]
    fn a_name_prints_its_document_too() {
        let path = DocumentPath::new("d/e/cat.json").unwrap();
        let name = ItemName::new(path, "cat").unwrap();

        assert_eq!(name.to_string(), "cat@d/e/cat.json");
    }
}

/// The name of a class a sprite carries.
///
/// The language does not interpret classes; a palette may match a sprite by
/// one.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ClassName(String);

impl ClassName {
    /// Makes a class name from `name`.
    pub fn new<S>(name: S) -> Self
    where
        S: Into<String>,
    {
        Self(name.into())
    }

    /// The name as written.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl<'text, 'raw> TryFrom<nojson::RawJsonValue<'text, 'raw>> for ClassName {
    type Error = nojson::JsonParseError;

    fn try_from(value: nojson::RawJsonValue<'text, 'raw>) -> Result<Self, Self::Error> {
        Ok(Self::new(value.to_unquoted_string_str()?.as_ref()))
    }
}

impl core::fmt::Display for ClassName {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str(self.as_str())
    }
}

impl nojson::DisplayJson for ClassName {
    fn fmt(&self, f: &mut nojson::JsonFormatter<'_, '_>) -> core::fmt::Result {
        f.value(self.as_str())
    }
}
