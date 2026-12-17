//! A drawn frame and the pixels it holds.

use std::fmt;
use std::str::FromStr;

use crate::Size;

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

impl Rgba {
    /// Fully transparent, the pixel nothing painted.
    pub const TRANSPARENT: Self = Self {
        r: 0,
        g: 0,
        b: 0,
        a: 0,
    };

    /// Opaque black, the color `#000000`, and the color a palette paints ink
    /// with when it says nothing.
    pub const BLACK: Self = Self {
        r: 0,
        g: 0,
        b: 0,
        a: 255,
    };
}

impl FromStr for Rgba {
    type Err = &'static str;

    /// Reads `#rrggbb` or `#rrggbbaa`, either case.
    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let digits = text.strip_prefix('#').ok_or("a color starts with `#`")?;
        if !digits.bytes().all(|byte| byte.is_ascii_hexdigit()) {
            return Err("a color is written in hex digits");
        }
        let channel = |at: usize| {
            u8::from_str_radix(&digits[at..at + 2], 16).expect("the digits were checked")
        };
        match digits.len() {
            6 => Ok(Self {
                r: channel(0),
                g: channel(2),
                b: channel(4),
                a: 255,
            }),
            8 => Ok(Self {
                r: channel(0),
                g: channel(2),
                b: channel(4),
                a: channel(6),
            }),
            _ => Err("a color has 6 or 8 hex digits"),
        }
    }
}

impl fmt::Display for Rgba {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.a == 255 {
            write!(f, "#{:02x}{:02x}{:02x}", self.r, self.g, self.b)
        } else {
            write!(
                f,
                "#{:02x}{:02x}{:02x}{:02x}",
                self.r, self.g, self.b, self.a
            )
        }
    }
}

/// A rectangle of pixels a painting produced.
///
/// `pixels` holds `width * height` pixels in row order, top to bottom, left
/// to right; the pixel at `(x, y)` is `pixels[y * width as usize + x as usize]`.
/// A pixel nothing painted is `Rgba::TRANSPARENT`, which is not a background.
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

impl Frame {
    /// A frame of `size`, every pixel `Rgba::TRANSPARENT`.
    pub fn new(size: Size) -> Self {
        let len = size.width() as usize * size.height() as usize;
        Self {
            width: size.width(),
            height: size.height(),
            pixels: vec![Rgba::TRANSPARENT; len],
        }
    }
}
