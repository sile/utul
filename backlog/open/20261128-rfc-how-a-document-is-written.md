# RFC: How a document is written

## Summary

A document is written back as JSON with whatever layout the caller's
`JsonFormatter` sets up, and the crate says only one thing: the members
whose value is an array of words or of rows of cells are written on one
line. Everything else follows the caller.

## Motivation

A document is read and written back, and the text it is written as is read
by people as much as by the crate. Indenting a list of short values gives
it one line per value, which is more height than the list is worth:

```json
{
  "type": "sprite",
  "name": "cat",
  "classes": [
    "body"
  ],
  "pixels": [
    "⬛⬜⬛",
    "⬜⬛⬜"
  ]
}
```

The same goes for the `palettes` of a rendering, the `classes` of a sprite,
and the rows of a sprite's `pixels` and a tilemap's `tiles`. The values are
a word or a row, not an object, and a line each makes a three-word list as
tall as the item that holds it. A `placements`, an `ops`, a `colors` or a
`frames` list is a list of objects and is fine indented a line each, as JSON
usually does.

`nojson` can mix layouts within one value. `nojson::json(...)` gives one
value a formatter of its own, so

```rust
f.member("classes", nojson::json(|f| {
    f.set_indent_size(0);
    f.value(&self.classes)
}))
```

writes that member on one line at any position in the object, the last
member included, with every other member following the enclosing formatter.
So the question is not whether it can be done, but whether the language says
it is done, and by whom. This was checked against `nojson` 0.3.16.

## Design

A member whose value is an array of words or of rows of cells is written on
one line, the array and its elements alike; the rest follow whatever the
caller set up:

- `classes` of a `sprite`, and the `palettes` of a `rendering` (a list of
  references).
- `pixels` of a `sprite`, and `tiles` of a `tilemap`: the array and each
  row in it, so that the whole member is one line.
- Nothing else. The `placements` of a composition, the `ops` of an effect,
  the `frames` of a timeline, and the `colors` of a palette are lists of
  objects and are left as the caller's formatter writes them; the `ink`,
  `blank` and `tint` of a rule are a single value each.

This does not single out `pixels` or `tiles`: every array whose elements are
not objects is written on one line, which is what makes the rule one a
reader can hold. `pixels` on one line follows from the rule and is not a
rule of its own.

The per-member `nojson::json` call is what does it, as the Motivation shows,
and it is the only thing the crate does about layout: an item never sets
the indent of a whole value, and a caller writing compact JSON gets compact
JSON for these members too, since the indent size is already 0.

When the caller has set two spaces per level and spacing on -- the form the
crate's own tests write -- an item looks like this:

```json
{
  "type": "rendering",
  "name": "main",
  "item": "scene",
  "palettes": ["warm"]
}
```

```json
{
  "type": "sprite",
  "name": "cat",
  "classes": ["body"],
  "pixels": ["⬛⬜⬛", "⬜⬛⬜"]
}
```

```json
{
  "type": "palette",
  "name": "p",
  "colors": [
    {"tint": "red", "ink": "#cc3333"},
    {"ink": "#000000"}
  ]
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
rules. Not chosen while the members need only an indent of 0.

**Short only the rows of `pixels` and `tiles`.** The picture reads as a
picture if each row is one line, and left alone the array around them is
indented as any other. Rejected: if a row goes on a line of its own, the
bracket lines around it are two lines that show nothing, and the member is
still the tallest part of a sprite. A rule that `pixels` is short because
it is a picture also says nothing about why `classes` is short.

## Open questions

- Should the crate pick the layout itself, so that a written document is
  byte for byte one form? No: the caller's formatter is the layout in
  `nojson`, and the crate only says what its own members do. The round trip
  tests compare text in the form they set up, not in a form the crate chose.
- Should `nojson` itself grow a way to write one member at another indent?
  No: `nojson::json` covers it, and the member-by-member form is the one the
  crate keeps, which is where a member's layout lives.

## Outcome
