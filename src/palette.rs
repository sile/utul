//! A palette: the colors the two kinds of cell take.

use crate::ClassName;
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

impl<'text, 'raw> TryFrom<nojson::RawJsonValue<'text, 'raw>> for PaletteColor {
    type Error = nojson::JsonParseError;

    fn try_from(value: nojson::RawJsonValue<'text, 'raw>) -> Result<Self, Self::Error> {
        crate::check_members(value, &["tint", "class", "ink", "blank"])?;
        let mut tint = None;
        if let Some(member) = value.to_member("tint")?.optional() {
            tint = Some(member.try_into()?);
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

impl nojson::DisplayJson for PaletteColor {
    fn fmt(&self, f: &mut nojson::JsonFormatter<'_, '_>) -> std::fmt::Result {
        f.object(|f| {
            if let Some(tint) = &self.tint {
                f.member("tint", tint)?;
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

/// What colors the two kinds of cell (ink and blank) take.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Palette {
    /// The name the palette is defined under.
    pub name: ItemName,
    /// The rules, in painting order: a later rule paints over an earlier one.
    pub colors: Vec<PaletteColor>,
}

impl<'text, 'raw> TryFrom<nojson::RawJsonValue<'text, 'raw>> for Palette {
    type Error = nojson::JsonParseError;

    fn try_from(value: nojson::RawJsonValue<'text, 'raw>) -> Result<Self, Self::Error> {
        crate::check_members(value, &["type", "name", "colors"])?;
        Ok(Self {
            name: value.to_member("name")?.required()?.try_into()?,
            colors: value.to_member("colors")?.required()?.try_into()?,
        })
    }
}

impl Palette {
    /// Writes the palette's members into `f`.
    pub fn fmt_members(&self, f: &mut nojson::JsonObjectFormatter<'_, '_, '_>) -> std::fmt::Result {
        f.member("name", &self.name)?;
        f.member("colors", &self.colors)?;
        Ok(())
    }
}

impl nojson::DisplayJson for Palette {
    fn fmt(&self, f: &mut nojson::JsonFormatter<'_, '_>) -> std::fmt::Result {
        f.object(|f| self.fmt_members(f))
    }
}
