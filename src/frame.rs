//! A drawn frame and the pixels it holds.

use alloc::{vec, vec::Vec};

use core::fmt;
use core::str::FromStr;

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

    /// Blends `src` over `self`, the way pixels with alpha are blended: a
    /// fully transparent `src` leaves `self`, a fully opaque one covers it,
    /// and one in between lets `self` show through.
    ///
    /// Both colors are kept unpremultiplied, as [`Rgba`] is, so the result
    /// is worked out in premultiplied space and converted back, rounding to
    /// the nearest value.
    pub(crate) fn blend(self, src: Self) -> Self {
        if src.a == 0 {
            return self;
        }
        if src.a == 255 {
            return src;
        }
        if self.a == 0 {
            return src;
        }
        let sa = src.a as u32;
        let da = self.a as u32;
        // The alpha of the result: `src` covers `sa`, and the part it does
        // not cover lets `self` show through by `da`.
        let out_a = sa * 255 + da * (255 - sa);
        let channel = |d: u8, s: u8| -> u8 {
            // Premultiplied: src*src.a + dst*dst.a*(1 - src.a), in units of
            // 255*255, then unpremultiplied by out_a.
            let premultiplied = (s as u32) * sa * 255 + (d as u32) * da * (255 - sa);
            ((premultiplied + out_a / 2) / out_a) as u8
        };
        Self {
            r: channel(self.r, src.r),
            g: channel(self.g, src.g),
            b: channel(self.b, src.b),
            a: ((out_a + 127) / 255) as u8,
        }
    }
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

    /// Draws `src` over the frame at `position`, blending each pixel with
    /// [`Rgba::blend`].
    ///
    /// A part of `src` that lands outside the frame is clipped away.
    /// Negative `x` or `y` puts the top-left of `src` outside the frame:
    /// the part that falls on it is drawn. The arithmetic is done in `i64`
    /// so that a position far outside the frame does not overflow.
    pub(crate) fn draw_over(&mut self, src: &Frame, position: crate::Position) {
        let (x, y) = (position.x as i64, position.y as i64);
        let (cw, ch) = (self.width as i64, self.height as i64);
        let (sw, sh) = (src.width as i64, src.height as i64);
        // The part of `src` that lands on the frame, in `src`'s own columns
        // and rows. A part with no column or row (right <= left or
        // bottom <= top) is a range nothing runs over.
        let left = (-x).max(0).min(sw);
        let right = (cw - x).max(0).min(sw);
        let top = (-y).max(0).min(sh);
        let bottom = (ch - y).max(0).min(sh);
        for sy in top..bottom {
            for sx in left..right {
                let at = (y + sy) as usize * self.width as usize + (x + sx) as usize;
                let s = src.pixels[sy as usize * src.width as usize + sx as usize];
                self.pixels[at] = self.pixels[at].blend(s);
            }
        }
    }
}
