# RFC: The form of a drawn frame

## Summary

A drawn frame is a rectangle of non-premultiplied 8-bit RGBA pixels, in row
order. The crate makes it, fills it with what a rendering paints, and hands
it back; the caller only reads it. Its size is the size of the rendering's
picture, and a pixel nothing painted is `[0, 0, 0, 0]`. It is part of
`20261128-rfc-the-public-api-of-the-crate`:
that RFC names the type, this one settles what a frame is made of.

## Motivation

A palette writes colours as `#rrggbb` or `#rrggbbaa`, four channels of eight
bits, so a frame has to hold those four and no fewer. The rectangle is what
`SPEC.md` draws -- a composition's canvas, a tilemap's cells, a sprite's grid
-- so a frame is the same rectangle, not a larger one with a background.

The caller does not size the frame or choose its background here. A painting
returns the picture's own rectangle, and a caller that wants a different
area or a background does that with the frame it gets back: the fields are
public, so it can crop or paint over them as it likes. The crate states the
fact -- one picture, its size, its pixels -- and the caller decides what to
do with it.

## Design

```rust
pub struct Rgba {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub a: u8,
}

pub struct Frame {
    pub width: u32,
    pub height: u32,
    pub pixels: Vec<Rgba>,
}
```

Both are re-exported at the crate root as `utul::Rgba` and `utul::Frame`.

- A pixel is `Rgba { r, g, b, a }`, **not premultiplied**. `#rrggbbaa` in a
  palette is its channels unchanged, and `#rrggbb` is `a = 255`. Nothing in
  the crate premultiplies, and a consumer that needs premultiplied pixels
  does it itself: premultiplying loses the colour of a transparent pixel,
  which `#00000000` in a palette sets deliberately.
- `pixels` is in row order, top to bottom, left to right, `width * height`
  of them. The i-th pixel is `pixels[y * width as usize + x as usize]`.
- A pixel nothing painted is `[0, 0, 0, 0]`. This is not a background:
  nothing has been painted there. A caller that wants a background paints
  it over the frame it got back.
- `width` and `height` are the picture's own size, so nothing is clipped and
  no pixel lies outside the frame. A caller that wants a smaller area crops
  the frame; a larger one is the caller's to fill.
- The fields are public and the caller may write them. The crate does not
  assume it is the only writer after it returns a frame, and nothing is
  hidden behind a method that would make a write look impossible.
- `Rgba` carries no helpers here: reading and writing `#rrggbb` is not what
  a frame is made of, and whether `Rgba` grows a constructor or a parser is
  a later question.

## Alternatives

**A frame the caller makes, cleared inside the renderer.** Rejected earlier
because it hands the area and the background to the caller. The painting now
returns the picture's own frame, and a caller that wants another area takes
it from this one, so the crate states the size and the caller still decides.

**A background colour member on `Frame`.** `Frame::new(width, height,
background)`. Rejected because a background is not part of a frame but of
what is done with it: a pixel that is a colour by accident is
indistinguishable from one a palette set.

**One byte per pixel (ink or blank) and the colours looked up later.**
Rejected: the palette's painting order is settled during the draw, and the
result is a colour, not a cell. A cell frame would carry the palette to every
consumer.

**Premultiplied alpha.** Rejected as above: it loses the colour of a
completely transparent pixel.

**A single `Vec<u8>` with a stride.** Rejected: it is a byte count, and
`Vec<Rgba>` answers the same questions and leaves the type saying what one
pixel is.

**A tuple `[u8; 4]` per pixel instead of `Rgba`.** Rejected: `pixel.0` and
`pixel[1]` do not say which channel they are, and a named field is the same
four bytes.

**Private fields with `width()`, `height()`, `pixel()`.** Rejected: the
caller reads facts the crate has already settled, and a method adds a
boundary the caller would have to work around to write a pixel.

## Open questions

- When the frame is written to a file is not this RFC's question: writing a
  file is the tool's, as `SPEC.md` says of a rendering.
- Does a frame carry the moment it was drawn at? Left to
  `20261128-rfc-how-time-is-asked-for`; this RFC settles only the rectangle.

## Outcome

Adopted. A frame is `utul::Frame` with public `width`, `height` and `pixels`
fields and no methods, holding a `Vec<utul::Rgba>` in row order. A pixel is
`utul::Rgba { r, g, b, a }`, non-premultiplied. The crate makes the frame
and hands it back at the picture's own size; a pixel nothing painted is
`[0, 0, 0, 0]`. The caller may read and write the fields freely, and crops,
backgrounds and premultiplication are its own work. `Rgba` carries no
helpers yet. Whether a frame carries the moment it was drawn at is left to
`20261128-rfc-how-time-is-asked-for`.
