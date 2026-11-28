# utul

A language / file format for describing pixel art.

- JSONC (JSON with comments): a document is an array of *items*.
- Every item is an object whose `type` names it.
- Items are named and referred to by name.
- Edited and viewed with `utu` (the tool that lives outside this crate).


## Status

This README is the specification. It is written one piece at a time; the
sections below say what is settled and what is still open.

Settled:

- the shape of a document
- referring to other documents (`name@path`)
- `sprite`
- `composition`
- `transformation`
- `alias`
- `tilemap`
- `timeline`
- how time combines (LCM)
- `palette`
- `tint`
- `rendering`
- the version header

Open: more transformations (flip / rotate / scaling), the colour model
beyond ink/blank, empty cells in a tilemap, how versions from `1.0` on are
read.


## A document

A document is a single JSONC file: an array of items.

- The **first** element is the header: an object holding nothing but `utul`,
  the version of the format the document is written in (see *Version*).
- Every other item is an **object**, and its `type` member names what kind of
  item it is.
- A key an item does not define is an **error**, never silently ignored.
- References do **not** depend on definition order: an item may refer to an
  item defined later in the file. Every name is resolved after the whole file
  is read.
- Within a document there is **one namespace shared by all items**: every
  item has a name, and a name must be unique across the whole document.
  Defining the same name twice is an error. A name never contains `@`.
- The one exception is the header, which has no name (see *Version*).


## Version

The first element of a document says which version of utul it is written in:

```jsonc
[
  {"utul": "0.1"},
  {"type": "sprite", "name": "dot", "pixels": ["⬛"]}
]
```

Rules:

- The version is a string of the form `major.minor`: two dot-separated
  decimal runs of digits, nothing else. `"0"`, `"0.1.2"` and `"0.1a"` are
  errors.
- The header must hold `utul` and nothing else. A document whose first
  element has any other key is an error.
- The header is required: a document whose first element is not a header, or
  which is empty, is an error.
- No other item may have an `utul` key.
- The version is matched exactly: an implementation of the format reads the
  documents it knows the version of, and refuses any other version as an
  error. The format is at `0.1` while it is being designed.
- The header has no name and is not part of the namespace; nothing can refer
  to it.
- How versions after `1.0` are to be read is not settled yet: until then,
  only an exact match is read.


## Other documents

A reference may name an item in another document, by putting `@` and a path
after the name:

```jsonc
{"type": "composition", "name": "scene", "width": 16, "height": 16,
 "items": [{"item": "grass@common.jsonc"}]}
```

Rules:

- In `name@path`, the name is everything before the **first** `@`, and the
  path is everything after it. The path may itself contain `@`.
- The path is relative to the document that writes the reference. An
  absolute path, or a path starting with `./` or `../`, is an error.
- Wherever an item may be referred to by name, `name@path` may be written
  instead. An alias may give such an item a local name, but it is not
  required.
- The two documents have **separate namespaces**: a name in one does not
  clash with a name in the other. A name reachable only through `@` is not
  part of this document's namespace.
- Every item of the other document is visible from outside; nothing is
  hidden. Its items refer to each other by their bare names inside their own
  namespace; those inner references are not visible from this document, but
  they still count when the item is drawn.
- The same document reached by two different references is the same document:
  its items are not duplicated.
- A document that (directly or indirectly) refers to itself is an error.


## `sprite`

The smallest unit of drawing: a grid of cells.

```jsonc
{"type": "sprite", "name": "cat-tail", "classes": ["body"], "pixels": ["⬛⬛"]}
```

Members:

- `name` (required) — a string; how the sprite is referred to.
- `pixels` (required) — an array of strings, one per row, top to bottom.
- `classes` (optional, default empty) — an array of strings. The language
  does not interpret them, except that a palette may match a sprite by them
  (see `palette`). A repeated class is ignored. Only a `sprite` has
  `classes`; no other item does.

Rules:

- A cell is exactly one character: `⬛` (ink) or `⬜` (blank). Any other
  character is an error.
- **All rows have the same length**: rows that differ in length are an error.
- An empty grid (`"pixels": []`) is allowed; it is a sprite 0 wide and 0 tall.
- There is no upper bound on the size.
- A sprite has no size of its own beyond its cells; its width and height come
  from the grid.
- Whether a blank cell shows at all is not the sprite's business: the
  palette gives it its colour, alpha included (see `palette`).


## `composition`

Several pictures overlaid in space into one picture.

```jsonc
{"type": "composition", "name": "cat", "width": 16, "height": 16,
 "items": [
   {"item": "cat-body"},
   {"item": "cat-tail", "x": 3, "y": 2}
 ]}
```

Members:

- `name` (required) — a string; how the composition is referred to.
- `width`, `height` (required) — the size of the canvas, in cells.
- `items` (optional, default empty) — the pictures overlaid, in order.

Each element of `items` is an object:

- `item` (required) — the name of the picture to place.
- `x`, `y` (optional, default 0) — where to place it, in cells, measured from
  the top-left corner of the canvas. Either may be **negative**, which puts
  the picture partly or wholly outside the canvas.

Rules:

- Elements are drawn in order: the last one is on top.
- The canvas is the visible area: whatever an element puts outside it is
  clipped away. A nested composition is clipped by its own size first, then
  by the enclosing one.
- `width` or `height` may be 0; an empty composition is a canvas that draws
  nothing.
- The same picture may be placed any number of times.
- `item` may refer to a `sprite`, a `composition`, a `transformation`, a
  `tilemap`, a `timeline`, a `tint`, or an alias of one. A composition that
  (directly or indirectly) refers to itself is an error.
- An element may be a picture that has time (a `timeline`, or a composition
  that does); `x` and `y` still apply, and the composition then has time too.
  Its length is the rule below.
- There is no upper bound on the size.
- As with `sprite`, what a blank cell looks like comes from the palette,
  not from the item.


## `transformation`

A picture derived from another by a sequence of operations.

```jsonc
{"type": "transformation", "name": "tail-clipped",
 "item": "cat-tail",
 "ops": [
   {"op": "clip", "x": 0, "y": 0, "width": 2, "height": 1}
 ]}
```

Members:

- `name` (required) — a string; how the result is referred to.
- `item` (required) — the picture the operations are applied to.
- `ops` (required) — the operations, applied in order. An empty list is
  allowed and gives the picture unchanged.

Rules:

- `item` may refer to a `sprite`, a `composition`, a `transformation`, a
  `tilemap`, a `timeline`, a `tint`, or to an alias of one. A name may
  carry `@path` (see *Other documents*). A transformation that (directly or
  indirectly) refers to itself is an error.
- Each element of `ops` is an object whose `op` member names the operation;
  a key the operation does not define is an error, as for items.
- The result is a picture like any other: it may be placed in a composition,
  transformed again, used as a tile of a tilemap, or put in a timeline.


### `clip`

```jsonc
{"op": "clip", "x": 0, "y": 0, "width": 2, "height": 1}
```

Keeps the rectangle of the picture and nothing else.

- `x`, `y` (required) — the top-left corner of the rectangle, in cells;
  neither may be negative.
- `width`, `height` (required) — the size of the rectangle in cells; either
  may be 0.

Rules:

- The rectangle must lie within the picture: `x + width` must not exceed the
  picture's width, and `y + height` its height. Going outside is an error.
- The result is `width` by `height`.


## `alias`

Another name for an item.

```jsonc
{"type": "alias", "name": "g", "item": "grass"}
```

Members:

- `name` (required) — the new name.
- `item` (required) — what it stands for.

Rules:

- An alias refers to any item: a `sprite`, a `composition`, a
  `transformation`, a `tilemap`, a `timeline`, a `tint` or another `alias`.
  Wherever an item may be referred to by name, an alias of it may be used
  instead.
- `item` may name an item in another document as `name@path` (see *Other
  documents*); this gives that item a name in the current document.
- The original name keeps working; the alias adds a second name.
- A cycle of aliases (`a` to `b` to `a`) is an error.
- An alias has no `classes`.
- The alias name shares the one namespace: it must not clash with any other
  item's name.


## `tilemap`

A picture built by tiling pictures on a grid.

```jsonc
{"type": "tilemap", "name": "field",
 "tiles": [
   ["grass", "grass", "road"],
   ["grass", "road",  "road"]
 ]}
```

Members:

- `name` (required) — a string; how the tilemap is referred to.
- `tiles` (required) — an array of rows, each an array of item names, top to
  bottom.

Rules:

- Every cell names a picture: a `sprite`, a `composition`, a `transformation`,
  a `timeline`, a `tint`, or an alias of one. There is no empty cell: every
  cell must name a picture.
- **All pictures used as tiles have the same size**, and that size is the cell
  size. If the pictures differ in size, it is an error.
- **All rows have the same length**: rows that differ in length are an error.
- An empty tilemap (`"tiles": []`) is allowed; it is a picture 0 wide and 0
  tall.
- The result is `cells across x cell width` by `cells down x cell height`.
- The result is a picture like any other: it may be placed in a composition,
  transformed, used as a tile of another tilemap, or put in a timeline.
- Tiles may have time (a `timeline`, or a picture that has one). The result
  then has time too; its length is the rule below.


## Time

A picture says how long one turn of itself is, and nothing more. Whether it
is drawn once and stopped, or drawn round and round, is said by the
`rendering` that draws it (its `repeat`), not by the picture.

A picture that has no time of its own (a `sprite`, or a composition or
`tilemap` built only from such pictures) counts as **1 unit** long.

### Length of a combination

When a `composition` or a `tilemap` combines pictures that have time, its
length is the **least common multiple (LCM)** of the lengths of its elements.

- Elements of length 0 (a `timeline` whose `duration`s add up to 0) are left
  out of the LCM: they are never drawn anyway.
- If nothing has time, the length is 1.
- The same rule applies in both a `composition` and a `tilemap`.


## `timeline`

Pictures shown one after another in time.

```jsonc
{"type": "timeline", "name": "walk",
 "frames": [
   {"item": "walk-1", "duration": 2},
   {"item": "idle", "start": 1, "duration": 3},
   {"item": "walk-2"}
 ]}
```

Members:

- `name` (required) — a string; how the timeline is referred to.
- `frames` (required) — the pictures shown, in order.

Each element of `frames` is an object:

- `item` (required) — the name of the picture to show. It may refer to a
  `sprite`, a `composition`, a `transformation`, a `tilemap`, a `tint`,
  another `timeline`, or an alias of one: a picture with or without time of
  its own.
- `start` (optional, default 0) — where in the referred picture playback
  begins, in units. It may not be negative, and it may not be as long as or
  longer than the referred picture, which is an error. A picture without time
  of its own is 1 unit long and cannot be started anywhere but its beginning,
  so `start` on it is an error.
- `duration` (optional, default 1) — how long it is shown, in units. It may
  be 0, which shows nothing. There is no upper bound; a `duration` longer than
  the referred picture loops it round.

Rules:

- A unit is a plain count; how many seconds a unit lasts is decided by the
  `timescale` of the `rendering` that draws it.
- A picture with no time of its own counts as 1 unit when put in a frame.
- An empty timeline (`"frames": []`) is allowed; its length is 0.
- **The length of a timeline is the sum of its elements' `duration`s.**
- **All pictures referred to by the frames must have the same size.** If they
  differ, it is an error. The result has that size.
- A timeline that (directly or indirectly) refers to itself is an error.
- The result is a picture like any other: it may be placed in a composition,
  transformed, used as a tile of a tilemap, or put in another timeline.


## `palette`

What colours the two kinds of cell (ink and blank) take.

```jsonc
{"type": "palette", "name": "warm",
 "colors": [
   {"tint": "red", "ink": "#c33"},
   {"class": "body", "ink": "#f80", "blank": "#fff0"},
   {"ink": "#000"}
 ]}
```

Members:

- `name` (required) — a string; how the palette is referred to.
- `colors` (required) — which colour each kind of cell takes, in order; an
  empty list is allowed.

Each element of `colors` is an object:

- `tint` (optional) — the name of a `tint` item; matches every sprite inside
  it (see `tint`).
- `class` (optional) — a class of a sprite to colour.
- `ink` (optional) — the colour of an ink cell.
- `blank` (optional) — the colour of a blank cell.

Rules:

- A colour is a string `#rrggbb` or `#rrggbbaa`; `#rrggbb` means alpha 255.
- `ink` defaults to black, `blank` to fully transparent (`#00000000`).
- An element with none of `tint` or `class` matches every sprite; it is how
  a palette gives its overall colours. An element with neither `ink` nor
  `blank` is allowed and sets nothing.
- An element with both `tint` and `class` matches a sprite only if it is
  inside that tint **and** has that class. An element with only `class`
  matches every sprite that has that class; an element with only `tint`
  every sprite inside that tint.
- The elements are a **painting order**: they are applied top to bottom, each
  one painting the sprites it matches, and a later element paints over an
  earlier one. An element paints only the parts it sets: one that sets only
  `ink` leaves `blank` as the elements before it left it.
- A `sprite` takes its colour from the elements that match it, wherever it
  is placed. Two placements of one sprite look the same unless a `tint`
  marks one of them apart.

A palette does not recolour anything by itself: a `rendering` says which
palettes to use, and without one no palette is used. A sprite takes a
different colour only through a different tint (see `tint`), and never
because of where it is placed.

More than one palette may be used at once. They are then laid end to end:
a `rendering` gives a list of palettes, and their `colors` are joined in
that order into one painting order, as if they were one long `colors` list.
So a later palette paints over an earlier one, and a palette that sets only
`ink` leaves the `blank` of the palettes before it alone. This is how one
palette may give the base colours and another only a few touches.


## `tint`

The same picture, set apart in the colour space, so that a palette may
colour it differently from the rest.

```jsonc
{"type": "tint", "name": "cat-red", "item": "cat"}
```

Members:

- `name` (required) — a string; the tint's own name. A palette selects it
  with `tint` to colour the picture's sprites by it.
- `item` (required) — the picture to tint.

Rules:

- `name` lives in the same namespace as every other item, so a tint can be
  referred to like any other item and two of one name are an error.
- `item` may refer to a `sprite`, `composition`, `transformation`, `tilemap`,
  `timeline`, or an alias of one, and may carry `@path` (see *Other
  documents*).
- Every sprite the picture is built from, however deeply, is inside this
  tint. A `sprite` itself has no tint; a `tint` item is the only thing that
  gives one.
- `tint` items may be nested. Each tints its own part of the picture: a
  sprite inside two of them is inside both, and the palette's rules decide
  which one colours it (see `palette`). There is no inheritance to settle:
  the tints are simply all there, and the palette paints over them in order.
- A tint is not a colour but a name the palette may know. A tint the palette
  has no rule for changes nothing, just as an unknown class changes nothing.
- The result is `item` unchanged: same size, same time. It is a picture like
  any other.
- A palette does not recolour anything by itself, so a `tint` item alone
  does not change any pixel either; the palette gives the tint its colours.
- This is how one shape takes two colours without writing the pixels twice:
  tint it twice with two `tint` items and let the palette give each tint its
  own colours.

A red cat whose tail alone is dark. The cat is tinted red, which covers the
whole of it; the tail sits inside that tint, and is tinted dark as well. The
palette paints red first and dark after it, so the tail ends up dark.

```jsonc
[
  {"type": "sprite", "name": "tail", "pixels": ["⬛⬛", "⬛⬛"]},
  {"type": "sprite", "name": "body", "pixels": ["⬛⬛", "⬛⬛", "⬛⬛"]},
  {"type": "tint", "name": "dark", "item": "tail"},
  {"type": "composition", "name": "cat-shape", "width": 2, "height": 5,
   "items": [
     {"item": "body"},
     {"item": "dark", "y": 3}
   ]},
  {"type": "tint", "name": "red", "item": "cat-shape"},
  {"type": "palette", "name": "p", "colors": [
    {"tint": "red", "ink": "#cc3333"},
    {"tint": "dark", "ink": "#882222"}
  ]}
]
```


## `rendering`

A picture with the settings it is meant to be drawn with.

```jsonc
{"type": "rendering", "name": "main", "item": "scene",
 "palettes": ["warm"], "timescale": 8, "repeat": true}
```

Members:

- `name` (required) — a string; how the rendering is referred to.
- `item` (required) — the picture to draw. It may refer to a `sprite`, a
  `composition`, a `transformation`, a `tilemap`, a `timeline`, a `tint`,
  or an alias of one, and may carry `@path` (see *Other documents*).
- `palettes` (optional) — the palettes to draw it with, in order. Each may
  carry `@path`.
- `timescale` (optional, default 8) — how many units make one second: one
  unit lasts `1 / timescale` seconds.
- `repeat` (optional, default `false`) — whether to draw the picture over
  and over. When `false`, one turn of the picture is drawn (as long as the
  picture's length, see *Time*) and it stops there. When `true`, it starts
  again from the beginning as it ends, until whatever draws it decides to
  stop.

Rules:

- A `rendering` is not a picture: it cannot be placed in a composition, put
  in a timeline, used as a tile, transformed, or tinted. Its only job is to
  say what to draw and how.
- A document may hold **any number** of renderings, each with its own name.
- The palettes are used together, joined end to end as described under
  `palette`.
- An omitted `palettes`, or an empty one, means no palette is chosen and the
  renderer's own colours are used.
- `timescale` is a non-zero 16-bit integer (1 to 65535): 8 is eight frames
  a second. An omitted `timescale` is 8.
- The name `main` is the one the renderer draws when it is not told
  otherwise. This is a convention, not a rule of the language: a document
  need not have a rendering called `main`, and one that has none is not an
  error.
- The renderer may be told to draw a rendering of any name.
- Because a rendering has a name like any item, an `alias` can give another
  rendering the name `main` when needed.
- Writing a rendered picture to a file is the tool's business, not the
  language's: a rendering says what may be drawn, not where it goes.
- Another document's renderings, reached by `name@path`, are just items of
  that document: they say nothing about this one.


## Not decided yet

- more transformations (flip / rotate / scaling)
- an op for time: slowing / resampling a timeline, so a timeline can be
  written at its natural granularity and brought to another tempo when it is
  combined with others (an idea only; details not settled)
- empty cells in a tilemap (a `null` cell?)
- how versions from `1.0` on are read
