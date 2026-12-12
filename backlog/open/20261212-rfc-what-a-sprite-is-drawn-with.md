# RFC: what a sprite is drawn with

## Summary

Settle what the function that draws a sprite takes and gives back. It takes
the sprite and the two colors its two kinds of cell are painted with, both
already decided, and it draws into the frame it is handed instead of making
one. Nothing about the drawing is left for later than this item.

## Motivation

The picture a frame is drawn from is a tree: a `rendering` names a picture, a
picture places and holds other pictures, and at the bottom of it sits a
`sprite`. Something has to walk the tree and paint, and the thing that paints
a sprite is the one piece of it that touches no other item. Today there is no
such piece: `Frame`, `Rgba`, `Sprite`, and `PaletteColor` all exist, and
nothing draws a cell.

Writing the walk before the bottom of it is settled means the walk is
rewritten once the bottom is. In particular, handing a sprite a
`PaletteColor` would make the sprite read a palette's rule, and returning a
`Frame` would decide that a sprite is drawn on its own rather than into the
picture that places it.

## Design

The function that draws a sprite takes:

- the `Sprite` to draw;
- the color an ink cell takes;
- the color a blank cell takes.

Both colors are plain `Rgba`: what a palette rule says is worked out before
the sprite is drawn, so the sprite never sees a `PaletteColor`, a `tint`, or
a `class`. A palette that gives no rule at all gives both cells
`[0, 0, 0, 0]`, the color a frame starts as.

It draws into a `Frame` it is handed, at a position, instead of making one:
the picture that places the sprite decides where it goes and how the frame is
sized, and a nested picture draws into the frame its parent is drawing into.
A cell lands outside the frame when the picture is placed partly outside it,
and those cells are dropped rather than refused.

Whether the frame and the position are a canvas type of its own, or the
function takes a `&mut Frame` and two numbers, is left to the item that
builds the walk; this item settles only that the sprite is drawn into a frame
it is given and that the two colors are decided before it is called.

## Alternatives

**Take a `PaletteColor` and paint the cells it matches.** This is the
smallest change from a file that already reads a palette, and it is what the
palette is for. It is turned down because a sprite would then know what a
palette rule is, and the rule's `tint` and `class` are questions about the
picture a sprite sits in, not about the sprite itself: asking them at the
bottom of the tree means passing the answer down as a color anyway.

**Return a `Frame` of the sprite's own size.** This draws a sprite on its own
and leaves the placing to whatever called it. It is turned down because a
composition or a tilemap draws many sprites into one picture, and copying each
one into place costs a frame per sprite; drawing into the frame that is
already there costs nothing.

**Take `Option<Rgba>` for both colors, with `None` meaning "do not paint".**
A cell with no color and a cell painted with `[0, 0, 0, 0]` are the same
pixels, so the extra state says nothing a reader cannot already say with a
color.

## Open questions

- Whether the ink and blank colors are handed down to the walk as one value
  of the crate's own or as two `Rgba`s, and whether that value carries the
  palette rule's position in the painting order. What settles it is the walk
  in [20261128-plan-implement-the-parser-and-evaluator](20261128-plan-implement-the-parser-and-evaluator.md),
  which is where the painted-over rules first need a place to live.

## Outcome

