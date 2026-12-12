//! How big a picture is.

/// The size of a picture, in cells.
///
/// A picture is drawn on a grid of cells, and its size is how many cells it
/// is across and how many down. A size of 0 in either direction is allowed,
/// and is a picture that draws nothing.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Size {
    /// How many cells across.
    pub width: u32,
    /// How many cells down.
    pub height: u32,
}

impl Size {
    /// The size of a picture with no cell: 0 across and 0 down.
    pub const EMPTY: Self = Self {
        width: 0,
        height: 0,
    };
}

impl<'text, 'raw> Size {
    /// Reads a size from the `width` and `height` members of `value`.
    pub(crate) fn from_members(
        value: nojson::RawJsonValue<'text, 'raw>,
    ) -> Result<Self, nojson::JsonParseError> {
        Ok(Self {
            width: value.to_member("width")?.required()?.try_into()?,
            height: value.to_member("height")?.required()?.try_into()?,
        })
    }

    /// Writes the size as the `width` and `height` members of `f`.
    pub(crate) fn fmt_members(
        &self,
        f: &mut nojson::JsonObjectFormatter<'_, '_, '_>,
    ) -> std::fmt::Result {
        f.member("width", self.width)?;
        f.member("height", self.height)?;
        Ok(())
    }
}
