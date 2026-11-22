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
- `sprite`
- `composition`
- `transformation`

Open: `tilemap`, more transformations (flip / rotate / scaling), time
(timelines / animations), `timescale`, palette / colors.


## A document

A document is a single JSONC file: an array of items.

- Each item is an **object**, and its `type` member names what kind of item it
  is.
- A key an item does not define is an **error**, never silently ignored.
- References do **not** depend on definition order: an item may refer to an
  item defined later in the file. Every name is resolved after the whole file
  is read.
- There is **one namespace shared by all items**: every item has a name, and a
  name must be unique across the whole document. Defining the same name twice
  is an error.


## `sprite`

The smallest unit of drawing: a grid of cells.

```jsonc
{"type": "sprite", "name": "cat-tail", "tags": ["body"], "pixels": ["⬛⬛"]}
```

Members:

- `name` (required) — a string; how the sprite is referred to.
- `pixels` (required) — an array of strings, one per row, top to bottom.
- `tags` (optional, default empty) — an array of strings. The language does
  not interpret them; they are for the tool (e.g. utu) to use.

Rules:

- A cell is exactly one character: `⬛` (ink) or `⬜` (blank). Any other
  character is an error.
- **All rows have the same length**: rows that differ in length are an error.
- An empty grid (`"pixels": []`) is allowed; it is a sprite 0 wide and 0 tall.
- There is no upper bound on the size.
- A sprite has no size of its own beyond its cells; its width and height come
  from the grid.
- Whether a blank cell is transparent or painted is decided by whatever
  renders the sprite (the tool), not by the sprite.


## `composition`

Several pictures overlaid in space into one picture.

```jsonc
{"type": "composition", "name": "cat", "width": 16, "height": 16,
 "tags": ["character"],
 "items": [
   {"item_name": "cat-body"},
   {"item_name": "cat-tail", "x": 3, "y": 2}
 ]}
```

Members:

- `name` (required) — a string; how the composition is referred to.
- `width`, `height` (required) — the size of the canvas, in cells.
- `items` (optional, default empty) — the pictures overlaid, in order.
- `tags` (optional, default empty) — as for `sprite`; a repeated tag is ignored.

Each element of `items` is an object:

- `item_name` (required) — the name of the picture to place.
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
- `item_name` may refer to a `sprite` or to another `composition`. A
  composition that (directly or indirectly) refers to itself is an error.
- There is no upper bound on the size.
- As with `sprite`, whether a blank cell is transparent or painted is decided
  by whatever renders it, not by the item.


## `transformation`

A picture derived from another by a sequence of operations.

```jsonc
{"type": "transformation", "name": "tail-clipped",
 "tags": ["fancy"],
 "item_name": "cat-tail",
 "ops": [
   {"op": "clip", "x": 0, "y": 0, "width": 2, "height": 1}
 ]}
```

Members:

- `name` (required) — a string; how the result is referred to.
- `item_name` (required) — the picture the operations are applied to.
- `ops` (required) — the operations, applied in order. An empty list is
  allowed and gives the picture unchanged.
- `tags` (optional, default empty) — as for `sprite`.

Rules:

- `item_name` may refer to a `sprite`, a `composition` or another
  `transformation`. A transformation that (directly or indirectly) refers to
  itself is an error.
- Each element of `ops` is an object whose `op` member names the operation;
  a key the operation does not define is an error, as for items.
- The result is a picture like any other: it may be placed in a composition
  or transformed again.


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


## Not decided yet

- `tilemap`
- more transformations (flip / rotate / scaling)
- time: timelines and animations
- `timescale`
- palette / colors
