# RFC: The public API of the crate

## Summary

Settle what `utul` hands its callers: a `Document` parsed from text and
looking its items up by name, a `Loader` the caller supplies so that
`name@path` is read without the crate touching the filesystem, a `Material`
that says how big and how long each rendering is, a `Frame` the caller makes
and a `Rendering` that paints into it, and a `DocumentError` that says where
it failed. What is decided here is only the shape a caller sees; how it is
built is the work that follows.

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
pub struct Document { /* the items, by name */ }

impl Document {
    pub fn parse(source: &str) -> Result<Self, DocumentError>;

    pub fn materialize<'d, L: Loader>(
        &'d self,
        loader: &mut L,
    ) -> Result<Material<'d>, DocumentError>;
}

pub struct Material<'d> { /* resolved references to other documents */ }

impl<'d> Material<'d> {
    pub fn renderings(&self) -> &[RenderingInfo];
    pub fn rendering(&self, name: &str) -> Result<Rendering<'d>, DocumentError>;
}

pub trait Loader {
    fn load(&mut self, path: &str) -> Result<String, String>;
}

pub struct RenderingInfo {
    pub name: String,
    pub width: u32,
    pub height: u32,
    pub length: u64,
    pub timescale: u16,
    pub repeat: bool,
}

pub struct Frame { /* width, height, pixels */ }

impl Frame {
    pub fn new(width: u32, height: u32) -> Self;
    pub fn width(&self) -> u32;
    pub fn height(&self) -> u32;
    pub fn pixel(&self, x: u32, y: u32) -> Option<[u8; 4]>;
    pub fn pixels(&self) -> &[[u8; 4]];
}

pub struct Rendering<'d> { /* one rendering, ready to paint */ }

impl<'d> Rendering<'d> {
    pub fn info(&self) -> &RenderingInfo;
    pub fn render(&self, frame: &mut Frame, at: u64) -> Result<(), DocumentError>;
}

pub struct DocumentError { /* what went wrong, and where */ }

impl DocumentError {
    pub fn position(&self) -> Option<Position>;
    pub fn path(&self) -> Option<&str>;
    pub fn message(&self) -> &str;
}

pub struct Position {
    pub line: u32,
    pub column: u32,
}
```

The calls run in this order, and each one hands the next what it needs:

1. `Document::parse(source)` reads the text and checks everything that can be
   checked in one file: the header, the JSON, the members of every item,
   unknown keys, the one namespace and duplicate names, the shape of
   `name@path`, and a cycle among the aliases of one document. A reference to
   another document -- and a name whose definition lives in one -- is left for
   the next step.
2. `Document::materialize(loader)` builds every picture the document holds:
   size and length for each, every reference checked against a definition,
   every `@path` read through `loader` once per path, and the length of
   another document's item known through what that document says about it.
   It returns a `Material`: the renderings the document holds, each with its
   name, size, length, `timescale` and `repeat`. The crate does not choose
   `main`; the list is there for the caller to choose from.
3. `Material::rendering(name)` picks one, then `Rendering::render(frame, at)`
   paints it into `frame` at unit `at` of the rendering's own length, `at`
   already taken modulo that length by the caller. The same `at` gives the
   same pixels every time, and `render` may be called any number of times.

The three calls are the whole life of a document: text, then structure, then
pixels. Each result borrows the one before it, so a `Material` cannot outlive
its `Document`, and a `Rendering` cannot outlive its `Material`.

Rules the shape keeps:

- The crate never reads a file. `Loader` is the caller's: it may serve text
  from memory, from a directory, or not at all.
- `Loader` is required, not optional, and takes a default implementation for
  memory: `impl Loader for &HashMap<String, String>`. Making it optional
  would give a document with `@path` a shape in which it can be parsed but
  not drawn, which is the one case the shape should make visible.
- A path is passed through exactly as it was written. The crate does not
  read it as a path of the filesystem, so a caller may map it to a key.
- What `Loader` is asked for is the set of paths the material needs, each
  once within one `materialize`: a document named twice is read once, and a
  document nothing is reached through is never read. Across two calls, the
  loader is asked again, since it is the one that reads.
- `Material` holds what was read, borrowing from `self`, and the text a
  loader returns is not kept: like the first document, a second one is a
  table of items once parsed.
- `RenderingInfo` is the settings plus what they add up to: the drawing is
  the picture's size and length, `length` is already the picture's own length
  and not multiplied by `repeat`, and `timescale` and `repeat` are reported
  because they are the rendering's and a caller drawing a screen may need
  them. A caller that owns neither may ignore them.
- `DocumentError` carries a message and where it was found: a position in a
  source when there is one, and the path of the document the error is in when
  it is not the one the call was made on. The message is for a person and is not something a
  caller matches on: what it may match on is the position and the path.
- The crate has no `Result<_, ()>`: every failure says something.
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

**A frame the crate makes for you**, `renderer.render(at) -> Frame`, so the
caller cannot pick the area or reuse a buffer. Rejected: drawing into a frame
the caller made is the same number of lines, and a screen drawing one frame
per tick reuses the buffer instead of allocating one per tick.

**A `Document` that reads itself**, with a `Document::load(path)` that takes a
file path. Rejected in Motivation: it decides what a path means for every
caller, and a document may not be in a file at all.

**Telling errors apart at the type level**, a type per item, or a generic
`DocumentError<T>`. Rejected while `0.1` is designed: every rule is still
moving, and one error type that says where is rewritten without a caller
noticing, where a type hierarchy is a change to every match arm.

## Open questions

- Is `Loader` `&mut self`, or `&self`? `&mut self`, so that a loader may
  cache: what it reads is state. A caller without state passes `&mut r` where
  `r` is a reader that borrows nothing mutable, which costs one `mut` at the
  call site.
- Does `Document` own its text? No: the text is only needed at parse time,
  and keeping it would make a document a copy of the file rather than a table
  of items.
- Is a rendering looked up by name, or held as a value? By name: a document
  may hold any number of them, and the string is how the caller was given the
  name in the first place, in `RenderingInfo`.
- How does a caller compare a frame with an expected picture in a test? With
  `pixels()` and a slice of `[u8; 4]`, which is what `tests/` does; no
  equality type is added ahead of a caller that needs one.
- Can `materialize` be called twice on one document? Yes. Whether the
  second call reads again is the loader's to decide, and a loader that keeps
  what it read answers without reading.

## Outcome
