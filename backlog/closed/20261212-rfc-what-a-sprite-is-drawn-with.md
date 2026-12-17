# RFC: what a sprite is drawn with

## Summary

Settle what a sprite is turned into a frame with: a call of the sprite's
own that takes the two colors its two kinds of cell are painted with, both
already decided, and gives back a frame of the sprite's own size. Nothing
about the drawing is left for later than this item.

## Motivation

`Frame`, `Rgba`, `Sprite` and `PaletteColor` all exist, and nothing draws a
cell. A sprite is where the picture a frame is drawn from bottoms out: a
`rendering` names a picture, a picture places and holds other pictures, and
the bottom of it is a grid of ink and blank cells. The thing that paints
those cells is the one piece of the drawing that touches no other item.

Writing the rest of the walk before this piece is settled means writing it
twice. In particular, handing a sprite a `PaletteColor` would make the
sprite read a palette's rule, and the rule's `tint` and `class` are questions
about the picture a sprite sits in, not about the sprite itself.

## Design

```rust
impl Sprite {
    pub fn to_frame(&self, colors: Colors) -> Frame;
}

pub struct Colors {
    pub ink: Rgba,
    pub blank: Rgba,
}
```

The frame it gives back is the sprite's own size, and every cell of it is
painted: an ink cell with `colors.ink` and a blank cell with `colors.blank`.
There is no cell left at `[0, 0, 0, 0]` unless a color says so. A palette that
gives no rule at all gives both cells `[0, 0, 0, 0]`, the color a frame
starts as, so a sprite with no palette leaves an empty frame.

Both colors are plain `Rgba`. What a palette rule says is worked out before
the sprite is drawn, so the sprite never sees a `PaletteColor`, a `tint` or
a `class`. That is what keeps this piece the one that touches no other item.

A frame per sprite is not how a whole picture is drawn: a composition or a
tilemap draws many sprites into one frame, and a frame made per sprite would
be copied into place one sprite at a time. That is optimization, and it is
taken up when the walk is built, in
`20261128-plan-implement-the-parser-and-evaluator` -- a call that draws into
a frame it is handed can be added beside `to_frame`, with `to_frame` written
in terms of it. This item settles only that a sprite is drawn with two
decided colors, and that what it gives back is a frame.

## Alternatives

**Take a `PaletteColor` and paint the cells it matches.** This is the
smallest change from a file that already reads a palette, and it is what the
palette is for. It is turned down because a sprite would then know what a
palette rule is, and the rule's `tint` and `class` are questions about the
picture a sprite sits in, not about the sprite itself: asking them at the
bottom of the tree means passing the answer down as a color anyway.

**Take `Option<Rgba>` for both colors, with `None` meaning "do not paint".**
A cell with no color and a cell painted with `[0, 0, 0, 0]` are the same
pixels, so the extra state says nothing a reader cannot already say with a
color.

**Two `Rgba`s rather than a `Colors`.** Turned down for a reader's sake: the
ink color and the blank color always travel together, and a call that takes
them as two arguments in a row is a call whose two colors a reader has to
keep in order.

**Draw into a frame the caller hands in.** This is what the rest of the walk
will do, and it is not turned down, only left for later: a sprite drawn
into a frame it is handed needs a position, and a position raises where the
picture that places the sprite sits, which is the walk's question rather
than this item's. `to_frame` is what can be settled and written now.

## Open questions

- Does drawing into a frame the caller hands in, and a canvas that carries
  the position and the clip a picture sits in, belong together? Both are the
  walk's, and neither changes what `to_frame` means: it is a frame of the
  sprite's size, drawn at the origin.

## Outcome

Implemented as written in `af56fad` (the commit that added `Rgba`
constants, `Colors::default()` and `Sprite::to_frame`), with its tests in
`tests/sprite.rs`:

- `Sprite::to_frame(&self, colors: Colors) -> Frame` exists and paints every
  cell: an ink cell with `colors.ink` and a blank cell with `colors.blank`,
  the frame being the sprite's own size.
- `Colors` is `{ ink: Rgba, blank: Rgba }`, and `Colors::default()` is
  `Rgba::BLACK` for ink and `Rgba::TRANSPARENT` for blank, which is what the
  language's own default is (`9957aea`).
- The sprite takes no `PaletteColor`, no `tint` and no `class`: what a
  palette rule says is worked out before the sprite is drawn.
- Drawing a sprite into a frame the caller hands in, and a canvas that
  carries position and clip, are left to the walk of the plan
  `20261128-plan-implement-the-parser-and-evaluator`, as the RFC says in
  *Alternatives* and *Open questions*.

This RFC does not depend on how a tint is recognised: that question
(`20261214-rfc-how-a-name-is-told-apart-once-resolved`) settles which colors
are passed to `to_frame`, not what `to_frame` does with them.
