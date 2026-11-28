# RFC: The form of a drawn frame

## Summary

A drawn frame is a rectangle of non-premultiplied 8-bit RGBA pixels, in row
order, owned by a `Frame` the caller makes and the renderer paints into. Its
size is the size of the rendering's picture, and a pixel nothing painted is
`[0, 0, 0, 0]`. It is part of
[20261128-rfc-the-public-api-of-the-crate](20261128-rfc-the-public-api-of-the-crate.md):
that RFC names the type, this one settles what a frame is made of.

## Motivation

A palette writes colours as `#rrggbb` or `#rrggbbaa`, four channels of eight
bits, so a frame has to hold those four and no fewer. The rectangle is what
`SPEC.md` draws -- a composition's canvas, a tilemap's cells, a sprite's grid
-- so a frame is the same rectangle, not a larger one with a background.

What is left is a decision with a cost the caller feels: **where the
background goes**. A rendering is drawn layer by layer, and each layer paints
only the parts it sets. A tool writing a PNG wants the transparent pixel kept
transparent (a sprite to be composited later); a tool drawing to a screen wants
the same pixel to be the terminal's own background, or black. If the frame
holds the answer, one of the two tools has to clear it first, and the frame
does not say what to clear it to. If the caller holds it, both tools say what
they mean.

## Design

```rust
pub struct Frame {
    width: u32,
    height: u32,
    pixels: Vec<[u8; 4]>,
}

impl Frame {
    pub fn new(width: u32, height: u32) -> Self;
    pub fn width(&self) -> u32;
    pub fn height(&self) -> u32;
    pub fn pixel(&self, x: u32, y: u32) -> Option<[u8; 4]>;
    pub fn pixels(&self) -> &[[u8; 4]];
}
```

- A pixel is `[r, g, b, a]`, **not premultiplied**. `#rrggbbaa` in a palette
  is its channels unchanged, and `#rrggbb` is `a = 255`. Nothing in the crate
  premultiplies, and a consumer that needs premultiplied pixels does it
  itself: premultiplying loses the colour of a transparent pixel, which
  `#00000000` in a palette sets deliberately.
- `pixels()` is in row order, top to bottom, left to right, `width * height`
  of them. Its byte layout is the one an image file takes (`u8` `r`, `g`,
  `b`, `a`), so writing a PNG is a header and this slice.
- `Frame::new` fills every pixel with `[0, 0, 0, 0]`. This is not a
  background: nothing has been painted there yet.
- A renderer paints nothing outside the frame: a frame smaller than the
  picture is drawn into, clipped, not an error; a frame larger is left
  transparent around it. The caller therefore chooses the area.
- `pixel()` returns `None` outside the frame, rather than wrapping or
  panicking.
- What a rendering with no palette (or no matching element) leaves a pixel as
  is left to the frame's own state: transparent from `Frame::new`, whatever
  the caller wrote into it otherwise. The frame is writable by the caller
  for exactly this -- `pixels` is not exposed, so a caller that wants a
  background writes it through a separate call the tool side adds later.

## Alternatives

**A frame of the picture's size only, cleared inside the renderer.** Simpler
for the caller, and it is what the renderer wants anyway. Rejected because
it takes the background from the caller: a screen drawing needs one, and the
renderer cannot know which.

**A background colour member on `Frame`.** `Frame::new(width, height,
background)`. Rejected because a background is not part of a frame but of
what is done with it: the renderer would then paint over a colour it did not
produce, and a pixel that is a colour by accident is indistinguishable from
one a palette set.

**One byte per pixel (ink or blank) and the colours looked up later.**
Rejected: the palette's painting order is settled during the draw, and the
result is a colour, not a cell. A cell frame would carry the palette to every
consumer.

**Premultiplied alpha.** Rejected as above: it loses the colour of a
completely transparent pixel.

**A single `Vec<u8>` with a stride.** Rejected: it is a byte count, and
`width * height` of `[u8; 4]` answers the same questions and leaves the type
saying what one pixel is.

## Open questions

- Does `Frame` know its size must match the picture? It does not, and
  clipping says the caller chooses the area. A `Renderer::size()` gives the
  picture's own size to compare with.
- When the frame is written to a file is not this RFC's question: writing a
  file is the tool's, as `SPEC.md` says of a rendering.

## Outcome
