//! A rendering: a picture with the settings it is meant to be drawn with.

use crate::ItemName;
use crate::ItemRef;
use crate::Timescale;

/// A picture with the palettes that paint it and the speed it runs at.
///
/// A rendering is not a picture: it is never placed, tiled, transformed,
/// tinted, or drawn inside another picture. Its job is to say what to draw
/// and how. Whether a picture is drawn once or round and round is not said
/// here: that is up to whatever draws it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Rendering {
    /// The name the rendering is defined under.
    pub name: ItemName,
    /// The picture to draw.
    pub item: ItemRef,
    /// The palettes to draw it with, in order. Empty means no palette.
    pub palettes: Vec<ItemRef>,
    /// How many ticks make one second.
    pub timescale: Timescale,
}

impl<'text, 'raw> TryFrom<nojson::RawJsonValue<'text, 'raw>> for Rendering {
    type Error = nojson::JsonParseError;

    fn try_from(value: nojson::RawJsonValue<'text, 'raw>) -> Result<Self, Self::Error> {
        crate::check_members(value, &["type", "name", "item", "palettes", "timescale"])?;
        Ok(Self {
            name: value.to_member("name")?.required()?.try_into()?,
            item: value.to_member("item")?.required()?.try_into()?,
            palettes: match value.to_member("palettes")?.optional() {
                Some(palettes) => palettes.try_into()?,
                None => Vec::new(),
            },
            timescale: match value.to_member("timescale")?.optional() {
                Some(timescale) => timescale.try_into()?,
                None => Timescale::default_val(),
            },
        })
    }
}

impl Rendering {
    /// Writes the rendering's members into `f`.
    pub fn fmt_members(&self, f: &mut nojson::JsonObjectFormatter<'_, '_, '_>) -> std::fmt::Result {
        f.member("name", &self.name)?;
        f.member("item", &self.item)?;
        if !self.palettes.is_empty() {
            f.member("palettes", &self.palettes)?;
        }
        if self.timescale != Timescale::default_val() {
            f.member("timescale", self.timescale)?;
        }
        Ok(())
    }
}

impl nojson::DisplayJson for Rendering {
    fn fmt(&self, f: &mut nojson::JsonFormatter<'_, '_>) -> std::fmt::Result {
        f.object(|f| self.fmt_members(f))
    }
}
