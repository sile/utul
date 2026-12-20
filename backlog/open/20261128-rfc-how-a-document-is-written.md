# RFC: How a document is written

## Summary

A document is written back as JSON with whatever layout the caller's
`JsonFormatter` sets up, and the crate says only this: the rows of a
`sprite`'s `pixels` and the rows of a `tilemap`'s `tiles` each go on one
line. Everything else follows the caller.

## Motivation

A document is read and written back, and the text it is written as is read
by people as much as by the crate. Spreading a sprite's `pixels` over a line
a row writes a picture as a list:

```json
{
  "type": "sprite",
  "name": "cat",
  "pixels": [
    "⬛⬜⬛",
    "⬜⬛⬜"
  ]
}
```

A row is a run of cells, and a row per line is what makes it read as a
picture. A `tilemap`'s `tiles` are rows of cells in the same way. The other
members are a handful of words or a list whose elements are objects, where a
line each is fine and is what JSON usually does.

`nojson` can mix layouts within one value. `nojson::json(...)` gives one
value a formatter of its own, so

```rust
f.member("pixels", nojson::json(|f| {
    f.set_indent_size(0);
    f.value(&self.pixels)
}))
```

writes that member on one line at any position in the object, the last
member included, with every other member following the enclosing formatter.
So the question is not whether it can be done, but whether the language says
it is done, and by whom. This was checked against `nojson` 0.3.16.

## Design

Two members are written on one line, and the rest follow whatever the caller
set up:

- `pixels` of a `sprite`, and `tiles` of a `tilemap`: the array and each row
  in it, so that the whole member is one line.
- Nothing else. `classes`, the `placements` and `ops` of a composition and an
  effect, the `frames` of a timeline, the `colors` of a palette, the
  `palettes` of a rendering are left as the caller's formatter writes them.

The per-member `nojson::json` call is what does it, as the Motivation shows,
and it is the only thing the crate does about layout: an item never sets
the indent of a whole value, and a caller writing compact JSON gets compact
JSON for these members too, since the indent size is already 0.

When the caller has set two spaces per level and spacing on -- the form the
crate's own tests write -- an item looks like this:

```json
{
  "type": "sprite",
  "name": "cat",
  "classes": [
    "body"
  ],
  "pixels": ["⬛⬜⬛", "⬜⬛⬜"]
}
```

```json
{
  "type": "tilemap",
  "name": "field",
  "tiles": [["tail", "tail"], ["tail", "tail"]]
}
```

## Alternatives

**Leaving it to the caller.** A caller that wants a short member sets the
indent itself and never calls the crate's `DisplayJson` for that member.
Rejected as the whole answer: the caller would be writing the item's JSON by
hand, which is the form the crate is supposed to own.

**A layout type per item** (`SpriteText { pixels: usize, classes: usize }`
or the like). Rejected as too much: it puts a member's layout in the data,
where it has to be defaulted, kept when an item is cloned, and written by
whoever builds the item -- and the members are fixed, so the type adds
nothing a constant does not.

**Writing the object by hand with `JsonFormatter::inner_mut`.** The layout
can be exact -- the indent is the formatter's own, and any member can be
short -- at the price of writing the commas, the newlines and the closing
brace by hand, in a second place that has to agree with `nojson`'s own
rules. Not chosen while the member that needs it is one.

**Short members everywhere the shape is a row.** `classes` are short names
and `placements` are short objects, so the same argument could be made for
them. Rejected as the answer for now: a row of cells is the case where the
line is the picture, and a list of objects is what JSON indents. A member
that is wanted short later is one more `nojson::json` call.

## Open questions

- Should the crate pick the layout itself, so that a written document is
  byte for byte one form? No: the caller's formatter is the layout in
  `nojson`, and the crate only says what its own members do. The round trip
  tests compare text in the form they set up, not in a form the crate chose.
- Should `nojson` itself grow a way to write one member at another indent?
  No: `nojson::json` covers it, and the member-by-member form is the one the
  crate keeps, which is where a member's layout lives.

## Outcome
