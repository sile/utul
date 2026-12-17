//! How big a picture is.

use std::fmt;

/// The size of a picture, in cells.
///
/// A picture is drawn on a grid of cells, and its size is how many cells it
/// is across and how many down. A size of 0 in either direction is allowed,
/// and is a picture that draws nothing. Neither side may be over
/// [`MAX`](Size::MAX).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Size {
    width: u32,
    height: u32,
}

impl Size {
    /// The size of a picture with no cell: 0 across and 0 down.
    pub const EMPTY: Self = Self {
        width: 0,
        height: 0,
    };

    /// The most cells a picture may be across, and the most it may be down.
    ///
    /// A picture wider or taller than this is over the limit: it is not a
    /// size the language allows.
    pub const MAX: u32 = 1024;

    /// Makes a size of `width` by `height`.
    ///
    /// A side over [`MAX`](Self::MAX) is kept, as a size computed from a
    /// picture may be, so that the check can name the size it refused.
    pub fn new(width: u32, height: u32) -> Self {
        Self { width, height }
    }

    /// How many cells across.
    pub fn width(self) -> u32 {
        self.width
    }

    /// How many cells down.
    pub fn height(self) -> u32 {
        self.height
    }

    /// Whether either side is over [`MAX`](Self::MAX).
    pub fn is_over_limit(self) -> bool {
        self.width > Self::MAX || self.height > Self::MAX
    }
}

impl fmt::Display for Size {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} by {}", self.width, self.height)
    }
}

impl<'text, 'raw> Size {
    /// Reads a size from the `width` and `height` members of `value`.
    ///
    /// A side over [`MAX`](Size::MAX) is an error.
    pub(crate) fn from_members(
        value: nojson::RawJsonValue<'text, 'raw>,
    ) -> Result<Self, nojson::JsonParseError> {
        let width_member = value.to_member("width")?.required()?;
        let width: u32 = width_member.try_into()?;
        if width > Self::MAX {
            return Err(width_member.invalid(format!(
                "a picture is at most {} cells across",
                Self::MAX
            )));
        }
        let height_member = value.to_member("height")?.required()?;
        let height: u32 = height_member.try_into()?;
        if height > Self::MAX {
            return Err(height_member.invalid(format!(
                "a picture is at most {} cells down",
                Self::MAX
            )));
        }
        Ok(Self { width, height })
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
