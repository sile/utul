//! A drawn frame and the pixels it holds.

/// One pixel, with its channels not premultiplied.
///
/// A palette writes `#rrggbbaa` as these four channels unchanged, and
/// `#rrggbb` as the same with `a = 255`. Nothing in the crate premultiplies.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rgba {
    /// The red channel.
    pub r: u8,
    /// The green channel.
    pub g: u8,
    /// The blue channel.
    pub b: u8,
    /// The alpha channel; `255` is opaque.
    pub a: u8,
}

/// A rectangle of pixels a painting produced.
///
/// `pixels` holds `width * height` pixels in row order, top to bottom, left
/// to right; the pixel at `(x, y)` is `pixels[y * width as usize + x as usize]`.
/// A pixel nothing painted is `[0, 0, 0, 0]`, which is not a background.
///
/// The fields are public: a caller may crop, paint a background over, or
/// premultiply the frame as it likes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Frame {
    /// The frame's width in pixels.
    pub width: u32,
    /// The frame's height in pixels.
    pub height: u32,
    /// The pixels, row by row.
    pub pixels: Vec<Rgba>,
}
