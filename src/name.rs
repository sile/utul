//! Names an item or a class is written under, in the document it is
//! written in.

use alloc::string::String;

/// The name an item is written under, in the document it is written in.
///
/// A name may contain `@`; with no other document to refer to, `@` is an
/// ordinary character of a name, not a separator between a name and a path.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ItemName {
    local_name: String,
}

impl ItemName {
    /// Makes a name from `local_name`.
    pub fn new<S>(local_name: S) -> Self
    where
        S: Into<String>,
    {
        Self {
            local_name: local_name.into(),
        }
    }

    /// Reads the name written as `name` of an item.
    pub(crate) fn from_json_member(
        value: nojson::RawJsonValue<'_, '_>,
    ) -> Result<Self, nojson::JsonParseError> {
        let text = value
            .to_member("name")?
            .required()?
            .to_unquoted_string_str()?;
        Ok(Self::new(text.as_ref()))
    }

    /// Writes the name as the `name` member of an item.
    pub(crate) fn fmt_json_member(
        &self,
        f: &mut nojson::JsonObjectFormatter<'_, '_, '_>,
    ) -> core::fmt::Result {
        f.member("name", self.local_name())
    }

    /// The name the item is written under, in its document.
    pub fn local_name(&self) -> &str {
        &self.local_name
    }
}

impl core::fmt::Display for ItemName {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str(&self.local_name)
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

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::string::ToString;

    fn parse(text: &str) -> nojson::RawJsonOwned {
        nojson::RawJsonOwned::parse(text).expect("the test text is valid JSON")
    }

    #[test]
    fn name_keeps_its_local_name() {
        let name = ItemName::new("red");
        assert_eq!(name.local_name(), "red");
    }

    #[test]
    fn a_local_name_may_contain_at() {
        let name = ItemName::new("red@shared.json");
        assert_eq!(name.local_name(), "red@shared.json");
    }

    #[test]
    fn names_are_equal_when_their_local_name_is() {
        let red = ItemName::new("red");
        assert_eq!(red, ItemName::new("red"));
        assert_ne!(red, ItemName::new("blue"));
    }

    #[test]
    fn a_name_is_read_from_the_text_of_the_object_it_is_written_in() {
        let json = parse(r#"{"name": "cat"}"#);

        let name = ItemName::from_json_member(json.value()).expect("`cat` is a name");

        assert_eq!(name.local_name(), "cat");
    }

    #[test]
    fn a_name_written_with_at_is_read() {
        let json = parse(r#"{"name": "cat@other.json"}"#);

        let name = ItemName::from_json_member(json.value())
            .expect("`@` is an ordinary character of a name");

        assert_eq!(name.local_name(), "cat@other.json");
    }

    #[test]
    fn a_missing_name_is_not_read() {
        let json = parse(r#"{}"#);

        ItemName::from_json_member(json.value()).expect_err("the object has no `name`");
    }

    #[test]
    fn a_name_is_written_as_the_name_member() {
        let name = ItemName::new("cat");

        let text = nojson::object(|f| name.fmt_json_member(f)).to_string();

        assert_eq!(text, "{\"name\":\"cat\"}");
    }

    #[test]
    fn a_name_prints_its_local_name() {
        let name = ItemName::new("cat");

        assert_eq!(name.to_string(), "cat");
    }
}
