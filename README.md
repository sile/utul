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

Open: `tilemap`, spatial composition, offsets/anchors, time (timelines /
animations), `timescale`, palette / colors.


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


## Not decided yet

- `tilemap`
- spatial composition (overlaying items)
- offsets / anchors
- time: timelines and animations
- `timescale`
- palette / colors
