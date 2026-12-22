# RFC: How a document is written

## Summary

A document is written back as JSON with whatever layout the caller's
`JsonFormatter` sets up. The crate has no indent of its own: it changes
the layout only where the standard newline makes a value harder to read,
and it makes that change one item kind at a time.

Decided so far: the header `{"utul": "0.1"}` is written on one line, a
`sprite`'s `classes` are written on one line, a `tilemap`'s `tiles` are
written a row to a line, each row's cells on the same line, a `palette`'s
`colors` are written a rule to a line, a `tint` has nothing to change
-- it has no `classes` -- and a `rendering`'s `palettes` are left to the
caller's formatter; an `effect`'s `ops` are left to the caller's formatter
too, a `timeline`'s `frames` are written a frame to a line with each frame
on one line, and everything else about those kinds, `pixels` included,
follows the caller's formatter.

An array is laid out the caller's way: the brackets open and close on lines
of their own, and an element only goes on one line when that element is
itself a short object or row (a `tilemap` row, a `palette` rule, a
`placement`). `classes` is the one exception: the whole array is written on
one line. The reason is that `classes` is a set, not a list -- its order
carries no meaning and it is written as one short cluster of words --
whereas `palettes` and `placements` are lists whose order is the drawing
order. The JSON text of a set and of a list looks alike, but the two are
different things, and only the set is written on one line.

These decisions were written and checked against `nojson` 0.3.17. In
`nojson` 0.3.16 an array element's value could change the layout of the
array's own separators around it (a nested `set_indent_size(0)` removed the
newline the outer array wrote before the next element), so a row written on
one line could not sit in an array of rows written one to a line. 0.3.17
restores the formatter settings around an element's value and member's
value; that is what makes the `tiles` decision expressible, and the crate
requires 0.3.17.

## Motivation

A document is read and written back, and the text it is written as is read
by people as much as by the crate. The caller decides whether the document
is indented at all and by how much: that is the caller's `nojson` formatter,
and the crate has no indent of its own.

Within a document that is indented, the standard newline gives every
element of an array a line of its own. For a list of short words that is
more height than the list is worth:

```json
{
  "type": "sprite",
  "name": "cat",
  "classes": [
    "body",
    "tail"
  ],
  "pixels": [
    "⬛⬜",
    "⬜⬛"
  ]
}
```

For `classes` the list is at most a few words, so the line each is unnecessary
height; writing the member on one line fixes it:

```json
  "classes": ["body", "tail"],
```

`pixels` is not treated the same way: its rows read as a picture when each
row is on its own line, and folding them onto one line makes the picture
stop looking like one in an editor. The standard newline is right for it, and
for anything else that reads as a shape rather than as a list of words.

The layout is decided one item kind at a time, because the reason differs
from kind to kind: a list of words is not a picture, and a kind whose
members are lists of objects may need no change at all. Each decision below
names the member, why, and the text it makes.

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

The crate has no indent of its own. It writes every value with the
formatter the caller gave it, and only a value that needs it is written
with a `nojson::json(...)` of its own, which sets the indent size for that
value alone. A caller writing compact JSON gets compact JSON throughout;
a caller who sets two spaces per level and spacing on gets the standard
pretty form, except for the members listed here.

The decisions are made and written down one item kind at a time, each in
this section, so that a member no kind has decided yet stays in the
standard form.

### The header

- `{"utul": "0.1"}`: the document's first element, the version header, is
  written on one line. It holds one short member whose value says which
  version the document is; a line each for the braces and the member adds
  three lines to the top of every document for one word of data.

When the caller has set two spaces per level and spacing on, the header is
written `{ "utul": "0.1" }`, and the items after it follow as usual.

The header is written with `nojson::json(|f| { f.set_indent_size(0); ... })`
around the object, which is the same call the decided members use.

### `sprite`

- `classes`: written on one line, the bracket and its words alike:
  `"classes": ["body", "tail"]`. The list is at most a few words, and a
  line each is more height than it is worth.
- `pixels`: left to the caller's formatter. Each row on its own line is
  what makes the grid read as a picture; one line for the whole member
  would not.

When the caller has set two spaces per level and spacing on, a sprite is
written like this:

```json
{
  "type": "sprite",
  "name": "cat",
  "classes": ["body", "tail"],
  "pixels": [
    "⬛⬜",
    "⬜⬛"
  ]
}
```

And with no indent, `classes` is written as `"classes":["body","tail"]`
like every other member.

The member is written with the `nojson::json` call in the Motivation, the
same one every decided member uses.

### `tilemap`

- `tiles`: written a row to a line, the cells of a row on that line:
  `["grass", "road"]`. A tilemap is a grid of names, and each row on its
  own line is what makes the grid read as a grid; the cells inside a row are
  not a picture (unlike `pixels`, whose rows are) but a short list, so they
  go on one line.

When the caller has set two spaces per level and spacing on, a tilemap is
written like this:

```json
{
  "type": "tilemap",
  "name": "field",
  "tiles": [
    ["grass", "road"],
    ["road", "grass"]
  ]
}
```

And with no indent, each row is `["grass","road"]` and the rows are
separated by commas as usual.

Each row is a `nojson::json(|f| { f.set_indent_size(0); f.array(...) })`
around the row's cells; the outer `tiles` array keeps the caller's
formatter, so the rows are one to a line.

### `palette`

- `colors`: written a rule to a line: `{ "tint": "red", "ink": "#cc3333" }`.
  A rule is a short object -- a tint or a class and a colour or two -- and
  one rule takes a line of its own the way `tilemap`'s rows do. The rules
  inside one rule are not a grid or a picture, so the rule stays on one
  line rather than spreading its members over lines.

When the caller has set two spaces per level and spacing on, a palette is
written like this:

```json
{
  "type": "palette",
  "name": "p",
  "colors": [
    { "tint": "red", "ink": "#cc3333" },
    { "class": "body", "ink": "#ff8800", "blank": "#ffffff00" }
  ]
}
```

And with no indent, each rule is `{"tint":"red","ink":"#cc3333"}` and the
rules are separated by commas as usual.

Each rule is a `nojson::json(|f| { f.set_indent_size(0); ... })` around the
rule's object; the outer `colors` array keeps the caller's formatter, so
the rules are one to a line.

### `tint`

Nothing is changed: neither of the tint's members, `name` and `item`, is a
list, and the tint has no `classes` (classes are a `sprite`'s). The tint is
written like every other item, with the caller's formatter:

```json
{
  "type": "tint",
  "name": "night",
  "item": "cat"
}
```

### `composition`

- `placements`: the array keeps the caller's formatter -- the brackets on
  their own lines and one placement to a line -- and each placement object
  is written on one line: `{ "item": "cat-tail", "x": 3, "y": 2 }`. A
  placement is a short object, like a `palette` rule, so it goes on one
  line; the array itself is a list whose order is the drawing order, not a
  set, so it is not written on one line the way `classes` is.

When the caller has set two spaces per level and spacing on, a composition
is written like this:

```json
{
  "type": "composition",
  "name": "cat",
  "width": 16,
  "height": 16,
  "placements": [
    { "item": "cat-body" },
    { "item": "cat-tail", "x": 3, "y": 2 }
  ]
}
```

And with no indent, each placement is `{"item":"cat-body"}` and the
placements are separated by commas as usual.

Each placement is a `nojson::json(|f| { f.set_indent_size(0); ... })` around
the placement's object; the outer `placements` array keeps the caller's
formatter, so the placements are one to a line, the same call the palette's
rules use.

### `effect`

- `ops`: left to the caller's formatter, both the array and each operation
  object. An operation is not a short object like a `palette` rule or a
  `placement` -- `clip` alone holds six members -- and a larger operation
  (`repeat`, `map` and the like) is expected to come. Writing an object
  whose size is not known on one line would have to be decided again for
  every operation that grows too long, so the operation keeps the standard
  newline and the array keeps the caller's formatter, the way `pixels` and
  `palettes` do.

When the caller has set two spaces per level and spacing on, an effect is
written like this:

```json
{
  "type": "effect",
  "name": "tail",
  "item": "cat-tail",
  "ops": [
    {
      "op": "clip",
      "x": 1,
      "y": 0,
      "width": 2,
      "height": 1
    }
  ]
}
```

And with no indent, `ops` is written as
`"ops":[{"op":"clip","x":1,"y":0,"width":2,"height":1}]` like every
other member.

### `timeline`

- `frames`: the array keeps the caller's formatter -- the brackets on
  their own lines and one frame to a line -- and each frame object is
  written on one line: `{ "item": "walk-1", "duration": 2 }`. A frame is a
  short object, a reference and at most `start` and `duration`, like a
  `placement`, so it goes on one line; the array is a list whose order is
  the order the pictures are shown in, not a set, so it is not written on
  one line the way `classes` is.

When the caller has set two spaces per level and spacing on, a timeline is
written like this:

```json
{
  "type": "timeline",
  "name": "walk",
  "frames": [
    { "item": "walk-1", "duration": 2 },
    { "item": "walk-2" }
  ]
}
```

And with no indent, each frame is `{"item":"walk-1","duration":2}` and
the frames are separated by commas as usual.

Each frame is a `nojson::json(|f| { f.set_indent_size(0); ... })` around the
frame's object; the outer `frames` array keeps the caller's formatter, so
the frames are one to a line, the same call the composition's placements
use.

### `alias`

Nothing is changed: an alias is two references, `name` and `item`, neither a
list and neither a set, so it is written like every other item, with the
caller's formatter (the same as `tint`):

```json
{
  "type": "alias",
  "name": "kitty",
  "item": "cat"
}
```

### `rendering`

- `palettes`: left to the caller's formatter. Unlike `classes`, it is not a
  set of short words folded onto one line: it is a list whose order is the
  order the palettes are applied in, written as any array is, the brackets
  on their own lines and one palette to a line.

When the caller has set two spaces per level and spacing on, a rendering is
written like this:

```json
{
  "type": "rendering",
  "name": "main",
  "item": "scene",
  "palettes": [
    "warm",
    "light"
  ],
  "timescale": 8
}
```

And with no indent, `palettes` is written as
`"palettes":["warm","light"]` like every other member.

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

**A rule that applies to every array of words** ("an array whose elements
are not objects is written on one line"). This was tried and reverted: it
lumps `pixels` and `tiles` in with `classes` and `palettes`, and a picture
written as one long line stops looking like a picture in an editor. A rule a
reader can hold also says nothing about why one list is short and another
is not; the reason is what the kind is for, not what type its elements have.

**Shortening `pixels` too.** A sprite's rows might be folded onto one line
so the member takes one line, but then the grid no longer reads as a
grid. Rejected: `pixels` is a picture, and a picture wants its rows.

## Open questions

- Should the crate pick the layout itself, so that a written document is
  byte for byte one form? No: the caller's formatter is the layout in
  `nojson`, and the crate only says what its own members do. The round trip
  tests compare text in the form they set up, not in a form the crate chose.
- Should `nojson` itself grow a way to write one member at another indent?
  No: `nojson::json` covers it, and the member-by-member form is the one the
  crate keeps, which is where a member's layout lives.

## Outcome

Every item kind has its layout decided and tested; the decisions are in
`## Design` above, one kind at a time. The header and the members that
changed are written with `nojson::json(|f| { f.set_indent_size(0); ... })`
and everything else follows the caller's formatter.

- `d045998`: the header `{"utul": "0.1"}` on one line, with its test.
- `6f1da2b`: each `palette` rule on one line.
- `7b59cfd`: a `tint` has no `classes`; nothing changes in code, only the
test `a_tint_is_written_with_the_caller_s_formatter`.
- `41a97ad`: a `rendering`'s `palettes` left to the caller's formatter.
- `9b7f6d5`: each `composition` placement on one line.
- `7dd724d`: an `effect`'s `ops` left to the caller's formatter;
nothing changes in code.
- `a030300`: a `timeline`'s `frames` written a frame to a line with each
  frame on one line; an `alias` left to the caller's formatter, with its
test.

The earlier decisions the RFC records remain in their own commits: `classes`
on one line and `tiles` a row to a line needed `nojson` 0.3.17, and the
rule that was tried and reverted (`fad0d81`) is in `## Alternatives`.
