//! A palette: the colors the two kinds of cell take.

use crate::ClassName;
use crate::DocumentPath;
use crate::ItemName;
use crate::ItemRef;
use crate::Rgba;

/// One rule of a palette: which sprites it paints, and with what.
///
/// A rule with neither `tint` nor `class` matches every sprite. A rule sets
/// only the parts it holds: `ink`, `blank`, or both.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PaletteColor {
    /// The tint a sprite must be inside to be painted.
    pub tint: Option<ItemRef>,
    /// The class a sprite must have to be painted.
    pub class: Option<ClassName>,
    /// The color of an ink cell.
    pub ink: Option<Rgba>,
    /// The color of a blank cell.
    pub blank: Option<Rgba>,
}

impl PaletteColor {
    /// `colors` with the parts this rule holds painted over.
    ///
    /// A rule sets only the parts it holds: an `ink` alone leaves `blank` as
    /// `colors` had it, and the other way round. A rule setting neither
    /// gives `colors` back unchanged.
    pub(crate) fn paint(&self, colors: crate::Colors) -> crate::Colors {
        crate::Colors {
            ink: self.ink.unwrap_or(colors.ink),
            blank: self.blank.unwrap_or(colors.blank),
        }
    }

    /// Reads a rule written in the document at `path`.
    pub(crate) fn from_json_value(
        path: &DocumentPath,
        value: nojson::RawJsonValue<'_, '_>,
    ) -> Result<Self, nojson::JsonParseError> {
        crate::check_members(value, &["tint", "class", "ink", "blank"])?;
        let mut tint = None;
        if let Some(member) = value.to_member("tint")?.optional() {
            tint = Some(ItemRef::from_json_value(path, member)?);
        }
        let mut class = None;
        if let Some(member) = value.to_member("class")?.optional() {
            class = Some(member.try_into()?);
        }
        Ok(Self {
            tint,
            class,
            ink: color_member(value, "ink")?,
            blank: color_member(value, "blank")?,
        })
    }

    /// Writes the rule as it is written in the document at `path`.
    pub(crate) fn fmt_json_value(
        &self,
        path: &DocumentPath,
        f: &mut nojson::JsonFormatter<'_, '_>,
    ) -> std::fmt::Result {
        f.object(|f| {
            if let Some(tint) = &self.tint {
                tint.fmt_json_member(path, f, "tint")?;
            }
            if let Some(class) = &self.class {
                f.member("class", class)?;
            }
            if let Some(ink) = &self.ink {
                f.member("ink", ink.to_string())?;
            }
            if let Some(blank) = &self.blank {
                f.member("blank", blank.to_string())?;
            }
            Ok(())
        })
    }
}

/// Reads the color written under `name`, if the rule has one.
fn color_member(
    value: nojson::RawJsonValue<'_, '_>,
    name: &str,
) -> Result<Option<Rgba>, nojson::JsonParseError> {
    match value.to_member(name)?.optional() {
        None => Ok(None),
        Some(color) => {
            let text = color.to_unquoted_string_str()?;
            text.parse::<Rgba>()
                .map(Some)
                .map_err(|message| color.invalid(message))
        }
    }
}

/// What colors the two kinds of cell (ink and blank) take.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Palette {
    /// The name the palette is defined under.
    pub name: ItemName,
    /// The rules, in painting order: a later rule paints over an earlier one.
    pub colors: Vec<PaletteColor>,
}

impl Palette {
    /// Reads a palette written in the document at `path`.
    pub(crate) fn from_json_value(
        path: &DocumentPath,
        value: nojson::RawJsonValue<'_, '_>,
    ) -> Result<Self, nojson::JsonParseError> {
        crate::check_members(value, &["type", "name", "colors"])?;
        Ok(Self {
            name: ItemName::from_json_member(path, value)?,
            colors: value
                .to_member("colors")?
                .required()?
                .to_array()?
                .map(|value| PaletteColor::from_json_value(path, value))
                .collect::<Result<Vec<_>, _>>()?,
        })
    }

    /// Writes the palette's members as they are written in the document at
    /// `path`.
    pub(crate) fn fmt_json_members(
        &self,
        path: &DocumentPath,
        f: &mut nojson::JsonObjectFormatter<'_, '_, '_>,
    ) -> std::fmt::Result {
        self.name.fmt_json_member(f)?;
        f.member(
            "colors",
            nojson::json(|f| {
                f.array(|f| {
                    for color in &self.colors {
                        f.element(nojson::json(|f| color.fmt_json_value(path, f)))?;
                    }
                    Ok(())
                })
            }),
        )
    }
}
