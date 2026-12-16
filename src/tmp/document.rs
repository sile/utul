//! One document: the text of one file, and the items in it.

use crate::tmp::{DocumentPath, Item, ItemName};

/// One document: the text of one file, read into its items, and the path
/// the file is written at.
///
/// A document knows its own path: a reference written in it is joined to
/// that path at parse, so every name it holds already says which document
/// the item is written in.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Document {
    path: DocumentPath,
    items: Vec<Item>,
}

impl Document {
    /// Reads the text of one document written at `path`.
    ///
    /// Parsing takes the text and the path and nothing else: a document that
    /// names other documents reads the same way whether they exist or not.
    pub fn parse(path: DocumentPath, text: &str) -> Result<Self, nojson::JsonParseError> {
        let json = nojson::RawJson::parse(text)?;
        let mut elements = json.value().to_array()?;
        let header = elements
            .next()
            .ok_or_else(|| json.value().invalid("a document starts with a header"))?;
        read_header(header)?;
        let items = elements
            .map(|value| Item::from_json_value(&path, value))
            .collect::<Result<Vec<_>, _>>()?;
        let mut names = std::collections::BTreeSet::new();
        for item in &items {
            if !names.insert(item.name()) {
                return Err(json
                    .value()
                    .invalid(format!("`{}` is the name of two items", item.name().local_name())));
            }
        }
        Ok(Self { path, items })
    }

    /// The path the document is written at.
    pub fn path(&self) -> &DocumentPath {
        &self.path
    }

    /// The items of the document, in the order they are written.
    pub fn items(&self) -> &[Item] {
        &self.items
    }

    /// The item written under `name`, if the document has one.
    pub fn get_item(&self, name: &ItemName) -> Option<&Item> {
        self.items.iter().find(|item| item.name() == name)
    }
}

impl nojson::DisplayJson for Document {
    fn fmt(&self, f: &mut nojson::JsonFormatter<'_, '_>) -> std::fmt::Result {
        f.array(|f| {
            f.element(nojson::object(|f| {
                f.member("utul", crate::FORMAT_VERSION)
            }))?;
            for item in &self.items {
                f.element(nojson::object(|f| item.fmt_json_members(&self.path, f)))?;
            }
            Ok(())
        })
    }
}

/// Checks the first element of a document: an object holding `utul` and
/// nothing else, whose value is the version this crate reads.
fn read_header(value: nojson::RawJsonValue<'_, '_>) -> Result<(), nojson::JsonParseError> {
    crate::check_members(value, &["utul"])?;
    let version = value.to_member("utul")?.required()?;
    let text = version.to_unquoted_string_str()?;
    let text: &str = text.as_ref();
    let (major, minor) = text
        .split_once('.')
        .ok_or_else(|| version.invalid("the version is `major.minor`"))?;
    if !is_digits(major) || !is_digits(minor) {
        return Err(version.invalid("the version is `major.minor`"));
    }
    if text != crate::FORMAT_VERSION {
        return Err(version.invalid(format!(
            "this crate reads version {}",
            crate::FORMAT_VERSION
        )));
    }
    Ok(())
}

/// Whether `text` is a run of decimal digits, non-empty.
fn is_digits(text: &str) -> bool {
    !text.is_empty() && text.bytes().all(|byte| byte.is_ascii_digit())
}
