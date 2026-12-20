# RFC: Rename `render` to `draw`

## Summary

Rename the call that turns a rendering and a turn into a `Frame` from
`Library::render` to `Library::draw`. The `rendering` item, the Rust type
`Rendering` and `get_rendering` keep their names: the item is a noun, and
the verb that draws it is the one that changes.

## Motivation

The crate's words for the same act are two today. `SPEC.md` says a picture
is *drawn* everywhere -- a composition's elements "are drawn in order", a
new frame "is drawn there", a rendering is "a picture with the settings it
is meant to be drawn with" -- and `render` does not appear in `SPEC.md` at
all except as the noun `rendering` and the tool it calls a *renderer*.
The code follows the specification for the rest of the drawing vocabulary
(`Sprite::to_frame`, the plan's *Draw over space*, *Draw a timeline*), and
only the public call says `render`.

`Library::render` reads badly beside what it takes: it is given a
`Rendering`, so calling it *renders* a rendering. A rendering is a noun; what
a caller does with it is draw it. `get_rendering` followed by `draw` also
reads as the two steps they are, while `get_rendering` followed by `render`
repeats the word.

The rename is cheap now: `Library::render` is settled in
[20261128-rfc-the-public-api-of-the-crate](20261128-rfc-the-public-api-of-the-crate.md)
and is not implemented yet, so no caller holds the name.

## Design

- `Library::render(&self, rendering: &Rendering, tick: Ticks) ->
  Result<Frame, DocumentError>` becomes `Library::draw(&self, rendering:
  &Rendering, tick: Ticks) -> Result<Frame, DocumentError>`. The arguments,
  the result and the errors do not change. The rendering is the `&Rendering`
  that `get_rendering` handed out, as
  [20261128-rfc-the-public-api-of-the-crate](20261128-rfc-the-public-api-of-the-crate.md)
  settles.
- `get_rendering(&self, name: &ItemName) -> Option<&Rendering>` is unchanged,
  as is `Rendering`, the `rendering` item and every item's JSON `type`.
- The private helpers that draw one item into a frame are named the same
  word: `Item::draw` and each item type's `draw` (a `pub(crate)` method on
  `Sprite`, `Composition`, `Tint`, `Timeline` and the rest), and `timeline`
  uses *draw* in its documentation the way the rest of the crate does. No
  new public call besides `Library::draw` is added: the methods on the item
types stay crate-private.
- `SPEC.md` is unchanged: it already says *draw* and does not name the
  call.
- Backlog items that are open are edited to say `draw` where they named the
  call; closed ones are the record and are left as they are.
- There is no compatibility alias for `Library::render`: the crate is at
  `0.1` and the call has never shipped.

## Alternatives

**Keep `render`.** It is the word Rust uses for turning a scene into
pixels, and `SPEC.md` already names the tool a renderer. But the
specification's own verb is *draw* everywhere a picture is drawn, and the
call would be the one place in the crate that says otherwise; the cost of
changing it later, after a tool depends on it, is a breaking rename for a
word the specification never used.

**Rename the `rendering` item to `drawing`, so noun and verb agree.** Turned
down: `rendering` is an established name in the format and in the
specification, a rendering is not the act of drawing but the settings a
drawing is made with, and a `drawing` of settings reads like a picture.
The noun stays and only the verb moves.

**Name the private item methods `to_frame` after `Sprite::to_frame`.**
Turned down: `Sprite::to_frame` turns a sprite into a frame in one step
with the two colours it is handed, while an item's method has to resolve
references and carry palettes and tints down a tree. It is closer to what
`Library::draw` does one level up than to `to_frame`, and the word *draw*
is what the specification calls it.

## Open questions

None. The decision is only the name of one call; nothing it does changes.
The one thing that had to be settled beside it -- whether `draw` takes the
rendering's name or the `&Rendering` -- was settled in
[20261128-rfc-the-public-api-of-the-crate](20261128-rfc-the-public-api-of-the-crate.md):
it takes the `&Rendering`.

## Outcome

The rename is done. `Library::draw(&self, rendering: &Rendering, tick: Ticks)
-> Result<Frame, DocumentError>` is the public call, taking the `&Rendering`
the caller got from `get_rendering`; `get_rendering`, `Rendering` and the
`rendering` item keep their names. The private methods are `Item::draw` and
each item type's `draw`, `pub(crate)`. `SPEC.md` is unchanged, and the
closed backlog items are left as they are. No open backlog item named
`Library::render` any more; the plan's steps already said `Draw`.
