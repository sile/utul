//! Where a picture starts on a canvas.

/// Where a picture starts on a canvas, in cells.
///
/// The canvas' top-left corner is `(0, 0)`; a negative `x` or `y` puts the
/// picture partly or wholly outside the canvas.
///
/// One position comes before another if it is higher up, and if the two
/// are at the same height, if it is further left: `y` is compared first,
/// then `x`. This is row-major order, the order the cells of a sprite's
/// `pixels` are written in.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Position {
    /// How far down from the canvas' top edge the picture starts.
    pub y: i32,
    /// How far right of the canvas' left edge the picture starts.
    pub x: i32,
}

impl Position {
    /// Where a picture starts when no position is written: the corner of
    /// the canvas.
    pub const ORIGIN: Self = Self { x: 0, y: 0 };
}

impl<'text, 'raw> Position {
    /// Reads a position from the `x` and `y` members of `value`. A missing
    /// member is 0.
    pub(crate) fn from_members(
        value: nojson::RawJsonValue<'text, 'raw>,
    ) -> Result<Self, nojson::JsonParseError> {
        let x = match value.to_member("x")?.optional() {
            Some(member) => member.try_into()?,
            None => 0,
        };
        let y = match value.to_member("y")?.optional() {
            Some(member) => member.try_into()?,
            None => 0,
        };
        Ok(Self { x, y })
    }

    /// Writes the position as the `x` and `y` members of `f`, leaving out a
    /// member that is 0.
    pub(crate) fn fmt_json_members(
        &self,
        f: &mut nojson::JsonObjectFormatter<'_, '_, '_>,
    ) -> core::fmt::Result {
        if self.x != 0 {
            f.member("x", self.x)?;
        }
        if self.y != 0 {
            f.member("y", self.y)?;
        }
        Ok(())
    }
}
