# RFC: The public API of the crate

## Summary

Settle what `utul` hands its callers: a `Document` parsed from text and
looking its items up by name, a `Loader` the caller supplies so that
`name@path` is read without the crate touching the filesystem, a `Size` and a
`Time` a picture reports, a `Frame` and a `Renderer` that draws a `rendering`
into it, and a `ParseError` that says where in the text it failed. What is
decided here is only the shape a caller sees; how it is built is the work
that follows.

## Motivation

The crate exists to be linked by a tool, and the tool cannot be written before
it knows how to hand the crate a document and what it gets back. Two things
the shape decides are hard to change afterwards, because they reach every
caller:

- where the filesystem is. `name@path` names another file, and the crate has
  no directory of its own to resolve it against: a document's text is a
  string. A shape that reads files itself would guess, and the convention this
  project follows is that a library reports the fact and the caller decides
  what to do about it.
- what a drawn frame is. Drawing is what the crate is for, and a caller that
  cannot receive the pixels without copying a layout it guessed has no
  choice but to be rewritten with the crate.

Without a settled shape the implementation invents one per module, and the
first thing the tool has to do is argue with it.

## Design

```rust
pub struct Document { /* items, by name */ }

impl Document {
    pub fn parse(source: &str) -> Result<Self, DocumentError>;
    pub fn materialize(&self, loader: &mut impl Loader) -> Result<Material, DocumentError>;
}

pub trait Loader {
    fn load(&mut self, path: &str) -> Result<String, String>;
}

pub struct Material {
    pub width: u32,
    pub height: u32,
    pub length: u64,
    pub renderers: Vec<String>,
}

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
}

pub struct Rendering<'a> { /* the settings of one rendering */ }

impl<'a> Rendering<'a> {
    pub fn new(document: &'a Document, name: &str) -> Result<Self, DocumentError>;
    pub fn width(&self) -> u32;
    pub fn height(&self) -> u32;
    pub fn length(&self) -> u64;
}

impl<'a> Renderer<'a, '_, '_, '_, '_, '_, '_, '_> {
    pub fn render(&mut self, frame: &mut Frame, at: u64) -> Result<(), ();>
}

pub enum DocumentError { /* source position + what was wrong */ }
```

The calls run in this order, and each one hands the next what it needs:

1. `Document::parse(source)` reads the text and checks everything that can be
   checked in one file: the header, the JSONC, the members of every item,
   unknown keys, the one namespace and duplicate names, the shape of
   `name@path`, the names a document uses, and a cycle among those names.
   A reference it cannot check -- one that names a document -- is left for the
   next step.
2. `Document::materialize(loader)` builds every picture the document holds:
   size and length for each, the names that are only used checked against
   those that exist, and every `@path` read through `loader`, once per path.
   It returns the size and length of the renderings, which is the drawing
   they share, and their names: the crate does not choose `main`.
3. `Rendering::new(document, name)` picks one rendering, then
   `renderer(frame, at)` draws it at unit `at` of its own length, `at`
   already taken modulo that length by the caller.

Rules the shape keeps:

- The crate never reads a file. `Loader` is the caller's: it may serve text
  from memory, from a directory, or not at all.
- `Loader` is required, not optional, and takes a default implementation for
  memory: `impl Loader for &HashMap<String, String>`. Making it optional
  would give a document with `@path` a shape in which it can be parsed but
  not drawn, which is the one case the shape should make visible.
- A path is passed through exactly as it was written. The crate does not
  read it as a path of the filesystem, so a caller may map it to a key.
- No default name is chosen. A renderer for `main` is the tool's decision;
  the crate lists the names it found.
- No error is a panic: every failure is a `Result`.
- Errors are reported, not warned about: a document parses entirely or not at
  all, and a frame is drawn entirely or not at all.
- A `Frame` is
  [20261128-rfc-the-form-of-a-drawn-frame](20261128-rfc-the-form-of-a-drawn-frame.md):
  transparent until something paints it, and a rendering with no palette
  leaves its pixels as they are rather than guessing colours.

## Alternatives

**A visitor.** `Document::parse` gives an event stream rather than a
document, and the tool builds what it wants. Rejected: every caller would
rebuild the same item table and the same size and length arithmetic, and the
crate would read a file twice -- once to check it and once to draw it.

**A single call.** `build(source, loader, name, at) -> Frame` in one step.
Rejected as a convenience to add later, not as the API: the tool writes a
file and a person looks at it, and both want the same document parsed once
and drawn at many times, which one call cannot express.

**Reading the filesystem from the crate**, with a root directory the caller
passes. Rejected because it puts a policy in the library: what a relative
path means, and what an `@` in it means, is a decision the tool makes as it
is the one with a directory. It is also the case a caller may not have:
pixels and the documents behind them may come from somewhere that is not a
file.

**A `HashMap` of documents instead of a `Loader` trait.** Rejected: it
solves the one case of a tool with all documents in hand, and leaves the
case of reading them lazily -- every document read before the first frame,
which is the whole point of a table separate from the text. A trait with a
reference implementation gives both.

**A frame of one colour and an alpha mask.** Rejected in shape: it rules out
a picture whose alpha is part of the colour, which a palette writes by
`#rrggbbaa`.

**Telling errors apart at the type level**, a type per item, or a generic
`DocumentError<T>`. Rejected while `0.1` is designed: every rule is still
moving, and one error type that says where is rewritten without a caller
noticing, where a type hierarchy is a change to every match arm.

## Open questions

- Is `Loader` `&mut self`, or `&self`? `&mut self` because a loader caches,
  and a cache is state; a caller whose loader is a `&HashMap` gets `&mut`
  from `let mut r = &map;`.
- Does `Document` own its text? No: the text is only needed at parse time, and
  keeping it would make a document a copy of the file rather than a table of
  items.

## Outcome
