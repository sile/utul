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

impl nojson::DisplayJson for DocumentPath {
    fn fmt(&self, f: &mut nojson::JsonFormatter<'_, '_>) -> std::fmt::Result {
        f.value(self.as_str())
    }
}

/// Where an item is written: in this document, or in another.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum ItemRef {
    /// A name in the same document.
    Local(ItemName),
    /// A name in another document.
    External {
        /// The name in the other document.
        name: ItemName,
        /// The path to the other document.
        path: DocumentPath,
    },
}

impl ItemRef {
    /// The name the item is written under, in its own document.
    pub fn name(&self) -> &ItemName {
        match self {
            Self::Local(name) => name,
            Self::External { name, .. } => name,
        }
    }

    /// The document the item is written in, or `None` if it is this one.
    pub fn path(&self) -> Option<&DocumentPath> {
        match self {
            Self::Local(_) => None,
            Self::External { path, .. } => Some(path),
        }
    }

    /// The reference as written.
    pub fn as_str(&self) -> String {
        match self {
            Self::Local(name) => name.to_string(),
            Self::External { name, path } => format!("{name}@{}", path.as_str()),
        }
    }
}

impl<'text, 'raw> TryFrom<nojson::RawJsonValue<'text, 'raw>> for ItemRef {
    type Error = nojson::JsonParseError;

    fn try_from(value: nojson::RawJsonValue<'text, 'raw>) -> Result<Self, Self::Error> {
        let text = value.to_unquoted_string_str()?;
        match text.split_once('@') {
            None => {
                let name =
                    ItemName::new(text.as_ref()).expect("a string without `@` is an item name");
                Ok(Self::Local(name))
            }
            Some((name, path)) => {
                let name = ItemName::new(name).expect("the string was split at the first `@`");
                let path = DocumentPath::new(path).ok_or_else(|| {
                    value.invalid("a path must be relative, and must not use `.` or `..`")
                })?;
                Ok(Self::External { name, path })
            }
        }
    }
}

impl std::fmt::Display for ItemRef {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.as_str())
    }
}

impl nojson::DisplayJson for ItemRef {
    fn fmt(&self, f: &mut nojson::JsonFormatter<'_, '_>) -> std::fmt::Result {
        f.value(self.as_str())
    }
}
