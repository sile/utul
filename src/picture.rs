//! How big a picture is and how long it lasts.

use crate::Size;
use crate::Ticks;

/// The size of a picture and the length of one turn of it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct PictureInfo {
    /// How many cells across and down.
    pub size: Size,
    /// How many ticks one turn of the picture takes.
    pub duration: Ticks,
}
