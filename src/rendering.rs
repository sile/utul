//! A rendering: a picture with the settings it is meant to be drawn with.

use alloc::vec::Vec;

use crate::DocumentPath;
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

impl Rendering {
    /// Reads a rendering written in the document at `path`.
    pub(crate) fn from_json_value(
        path: &DocumentPath,
        value: nojson::RawJsonValue<'_, '_>,
    ) -> Result<Self, nojson::JsonParseError> {
        crate::check_members(value, &["type", "name", "item", "palettes", "timescale"])?;
        let name = ItemName::from_json_member(path, value)?;
        let item = ItemRef::from_json_member(path, value, "item")?;
        let mut palettes = Vec::new();
        if let Some(member) = value.to_member("palettes")?.optional() {
            for palette in member.to_array()? {
                palettes.push(ItemRef::from_json_value(path, palette)?);
            }
        }
        let timescale = match value.to_member("timescale")?.optional() {
            Some(timescale) => timescale.try_into()?,
            None => Timescale::default_val(),
        };
        Ok(Self {
            name,
            item,
            palettes,
            timescale,
        })
    }

    /// Writes the rendering's members as they are written in the document at
    /// `path`.
    pub(crate) fn fmt_json_members(
        &self,
        path: &DocumentPath,
        f: &mut nojson::JsonObjectFormatter<'_, '_, '_>,
    ) -> core::fmt::Result {
        self.name.fmt_json_member(f)?;
        self.item.fmt_json_member(path, f, "item")?;
        if !self.palettes.is_empty() {
            f.member(
                "palettes",
                nojson::json(|f| {
                    f.array(|f| {
                        for palette in &self.palettes {
                            f.element(nojson::json(|f| palette.fmt_json_value(path, f)))?;
                        }
                        Ok(())
                    })
                }),
            )?;
        }
        if self.timescale != Timescale::default_val() {
            f.member("timescale", self.timescale)?;
        }
        Ok(())
    }
}
