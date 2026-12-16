//! A reference to an item, and the path to the document it names.

use std::path::Path;

use crate::ItemName;

/// A path to another document.
///
/// A path is never empty, never starts with `/`, and none of its parts is
/// `.` or `..`: it only names a file under the directory the referring
/// document is written in. Only `/` separates parts, whatever the platform.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct DocumentPath(String);

impl DocumentPath {
    /// Makes a path from `path`, or returns `None` if it is empty, starts
    /// with `/`, or has a part that is `.` or `..`.
    pub fn new<S>(path: S) -> Option<Self>
    where
        S: Into<String>,
    {
        let path = path.into();
        if path.is_empty() || path.starts_with('/') {
            return None;
        }
        if path
            .split('/')
            .any(|part| part.is_empty() || part == "." || part == "..")
        {
            return None;
        }
        Some(Self(path))
    }

    /// Reads `other` as written in the document at `self`.
    ///
    /// The path is joined to the directory of `self`: `other` written in
    /// `d/e/bar.json` as `baz.json` names `d/e/baz.json`.
    pub fn join(&self, other: &DocumentPath) -> DocumentPath {
        let joined = match self.0.rsplit_once('/') {
            None => other.0.clone(),
            Some((dir, _)) => format!("{dir}/{}", other.0),
        };
        Self::new(joined).expect("joining two paths stays a path")
    }

    /// Reads `self` as written in the document at `dir_of`.
    ///
    /// This is the inverse of [`join`](Self::join): the path is made relative
    /// to the directory of `dir_of`. Returns `None` when `self` is not under
    /// that directory, so that no relative path without `..` names it.
    pub fn relative_to(&self, dir_of: &DocumentPath) -> Option<DocumentPath> {
        let dir = match dir_of.0.rsplit_once('/') {
            None => return Self::new(self.0.clone()),
            Some((dir, _)) => format!("{dir}/"),
        };
        let rest = self.0.strip_prefix(&dir)?;
        Self::new(rest)
    }

    /// The path as written.
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// The path as a `std::path::Path`.
    pub fn as_path(&self) -> &Path {
        Path::new(&self.0)
    }
}

impl std::fmt::Display for DocumentPath {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl<'text, 'raw> TryFrom<nojson::RawJsonValue<'text, 'raw>> for DocumentPath {
    type Error = nojson::JsonParseError;

    fn try_from(value: nojson::RawJsonValue<'text, 'raw>) -> Result<Self, Self::Error> {
        let path = value.to_unquoted_string_str()?;
        Self::new(path.as_ref())
            .ok_or_else(|| value.invalid("a path must be relative, and must not use `.` or `..`"))
    }
}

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

    /// Reads the reference written as the `member` of the object `value`,
    /// in the document at `path`.
    pub(crate) fn from_json_member(
        path: &DocumentPath,
        value: nojson::RawJsonValue<'_, '_>,
        member: &str,
    ) -> Result<Self, nojson::JsonParseError> {
        Self::from_json_value(path, value.to_member(member)?.required()?)
    }

    /// Writes the reference as it is written in the document at `path`.
    ///
    /// A reference in the document at `path` is written as its local name;
    /// one in another document is written as `name@path`, with the path made
    /// relative to the directory of `path`. The document is expected to be
    /// written at a path the reference can be read back from: a reference
    /// whose document is not under the directory of `path` fails to be
    /// written.
    pub(crate) fn fmt_json_value(
        &self,
        path: &DocumentPath,
        f: &mut nojson::JsonFormatter<'_, '_>,
    ) -> std::fmt::Result {
        let name = self.name().local_name();
        if self.path() == path {
            return f.value(name);
        }
        let relative = self.path().relative_to(path).ok_or(std::fmt::Error)?;
        f.value(format!("{name}@{relative}"))
    }

    /// Writes the reference as the `member` of an object, as it is written
    /// in the document at `path`.
    pub(crate) fn fmt_json_member(
        &self,
        path: &DocumentPath,
        f: &mut nojson::JsonObjectFormatter<'_, '_, '_>,
        member: &str,
    ) -> std::fmt::Result {
        f.member(member, nojson::json(|f| self.fmt_json_value(path, f)))
    }
}

impl std::fmt::Display for ItemRef {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.0.fmt(f)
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

    #[test]
    fn a_reference_in_the_same_document_is_written_as_its_local_name() {
        let at = DocumentPath::new("d/e/bar.json").unwrap();
        let item = ItemRef::new(ItemName::new(at.clone(), "red").unwrap());

        let text = nojson::json(|f| item.fmt_json_value(&at, f)).to_string();

        assert_eq!(text, "\"red\"");
    }

    #[test]
    fn a_reference_in_another_document_is_written_as_its_relative_path() {
        let at = DocumentPath::new("d/e/bar.json").unwrap();
        let shared = DocumentPath::new("d/e/shared.json").unwrap();
        let item = ItemRef::new(ItemName::new(shared, "red").unwrap());

        let text = nojson::json(|f| item.fmt_json_value(&at, f)).to_string();

        assert_eq!(text, "\"red@shared.json\"");
    }

    #[test]
    fn a_reference_is_written_back_as_it_was_read() {
        let at = DocumentPath::new("d/e/bar.json").unwrap();
        for text in [r#""red""#, r#""red@shared.json""#] {
            let json = parse(text);
            let item = ItemRef::from_json_value(&at, json.value()).expect("the reference is valid");

            assert_eq!(
                nojson::json(|f| item.fmt_json_value(&at, f)).to_string(),
                text
            );
        }
    }

    #[test]
    fn a_reference_prints_like_the_name_it_names() {
        let shared = DocumentPath::new("d/e/shared.json").unwrap();
        let name = ItemName::new(shared, "red").unwrap();
        let item = ItemRef::new(name.clone());

        assert_eq!(item.to_string(), "red@d/e/shared.json");
        assert_eq!(item.to_string(), name.to_string());
    }

    #[test]
    fn a_reference_in_a_document_outside_the_directory_fails_to_be_written() {
        let at = DocumentPath::new("d/e/bar.json").unwrap();
        let root = DocumentPath::new("shared.json").unwrap();
        let item = ItemRef::new(ItemName::new(root, "red").unwrap());

        let mut out = String::new();
        let result = std::fmt::write(
            &mut out,
            format_args!("{}", nojson::json(|f| item.fmt_json_value(&at, f))),
        );

        assert!(result.is_err());
    }

    #[test]
    fn a_path_is_joined_to_the_directory_of_the_document_that_writes_it() {
        let bar = DocumentPath::new("d/e/bar.json").unwrap();
        let written = DocumentPath::new("baz.json").unwrap();

        assert_eq!(bar.join(&written).as_str(), "d/e/baz.json");
    }

    #[test]
    fn a_path_under_the_same_directory_is_its_file_name() {
        let bar = DocumentPath::new("d/e/bar.json").unwrap();
        let baz = DocumentPath::new("d/e/baz.json").unwrap();

        assert_eq!(baz.relative_to(&bar).unwrap().as_str(), "baz.json");
    }

    #[test]
    fn a_path_outside_the_directory_has_no_relative_path() {
        let bar = DocumentPath::new("d/e/bar.json").unwrap();
        let root = DocumentPath::new("shared.json").unwrap();

        assert_eq!(root.relative_to(&bar), None);
    }
}
