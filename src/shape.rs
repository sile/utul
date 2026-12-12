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
