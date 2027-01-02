//! A reference to an item, by the name it is written under.

use crate::ItemName;

/// A reference to an item: the name it is known by, in the document it is
/// written in.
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

    /// Reads the reference written as a JSON string.
    ///
    /// The reference is a bare name; `@` is an ordinary character of a
    /// name, not a separator between a name and a path.
    pub(crate) fn from_json_value(
        value: nojson::RawJsonValue<'_, '_>,
    ) -> Result<Self, nojson::JsonParseError> {
        let text = value.to_unquoted_string_str()?;
        Ok(Self::new(ItemName::new(text.as_ref())))
    }

    /// Reads the reference written as the `member` of the object `value`.
    pub(crate) fn from_json_member(
        value: nojson::RawJsonValue<'_, '_>,
        member: &str,
    ) -> Result<Self, nojson::JsonParseError> {
        Self::from_json_value(value.to_member(member)?.required()?)
    }

    /// Writes the reference as its local name.
    ///
    /// A reference is written as its local name: with no other document to
    /// name, the name is all there is to write.
    pub(crate) fn fmt_json_value(
        &self,
        f: &mut nojson::JsonFormatter<'_, '_>,
    ) -> core::fmt::Result {
        f.value(self.name().local_name())
    }

    /// Writes the reference as the `member` of an object.
    pub(crate) fn fmt_json_member(
        &self,
        f: &mut nojson::JsonObjectFormatter<'_, '_, '_>,
        member: &str,
    ) -> core::fmt::Result {
        f.member(member, nojson::json(|f| self.fmt_json_value(f)))
    }
}

impl core::fmt::Display for ItemRef {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        self.0.fmt(f)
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
    fn a_reference_is_a_name() {
        let json = parse(r#""red""#);

        let item = ItemRef::from_json_value(json.value()).expect("`red` is a name");

        assert_eq!(item.name().local_name(), "red");
    }

    #[test]
    fn a_reference_is_not_split_at_at() {
        let json = parse(r#""cat@a/b@c.json""#);

        let item = ItemRef::from_json_value(json.value()).expect("the reference is valid");

        assert_eq!(item.name().local_name(), "cat@a/b@c.json");
    }

    #[test]
    fn any_text_is_a_reference_name() {
        for text in [
            r#""cat@/common.json""#,
            r#""cat@./a.json""#,
            r#""cat@../a.json""#,
            r#""cat@a//b.json""#,
            r#""cat@a/""#,
            r#""cat@""#,
        ] {
            let json = parse(text);
            let item = ItemRef::from_json_value(json.value()).expect("the name is a name");
            assert_eq!(item.name().local_name(), &text[1..text.len() - 1]);
        }
    }

    #[test]
    fn a_reference_is_written_as_its_local_name() {
        let item = ItemRef::new(ItemName::new("red"));

        let text = nojson::json(|f| item.fmt_json_value(f)).to_string();

        assert_eq!(text, "\"red\"");
    }

    #[test]
    fn a_reference_is_written_back_as_it_was_read() {
        for text in [r#""red""#, r#""red@shared.json""#] {
            let json = parse(text);
            let item = ItemRef::from_json_value(json.value()).expect("the reference is valid");

            assert_eq!(nojson::json(|f| item.fmt_json_value(f)).to_string(), text);
        }
    }

    #[test]
    fn a_reference_prints_like_the_name_it_names() {
        let name = ItemName::new("red");
        let item = ItemRef::new(name.clone());

        assert_eq!(item.to_string(), name.to_string());
    }
}
