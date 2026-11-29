# RFC: The public API of the crate

## Summary

Settle the parts `utul` hands its callers and what each one is for: a
`Document` that is one file and reads its items by name, the check that
reaches across files, the thing that check hands back with a size and a
length for every rendering, a `Frame` the caller makes and a `Rendering` that
paints into it, and a `DocumentError` that says where it failed.

The crate does no I/O and defines no trait of its own for a caller to
implement: a document is read from text the caller has, and a document it
depends on is read by the caller and handed in too.

What is settled here is the composition: which parts there are, what each one
stands for, and which part does which job. The signatures, fields and
lifetimes of those parts are not settled here; each is a design of its own,
taken up once the parts are agreed on.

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

### The parts

- **`Document`** is **one file**. It stands for the text of one document and
  the items in it, and for nothing beyond that: an item named `name@path` in
  another file is not part of it. A reference to another document is a name
  the document uses, not an item it holds.
- **The documents a document depends on** are read by the caller and handed
  in as documents, not as text and not as a way to get text. The crate never
  reads a file, and it has no trait a caller implements to let it: what a
  path means, and which document answers to one, is decided before the crate
  is called. A `Document` is told about them after it is parsed, not while it
  is: parsing never waits for a second file.
- **The check across documents** is its own step, separate from parsing: a
  document and the documents it needs, given together, are checked for what
  one document cannot show -- every reference met, and no cycle through a
  file. It is where the size and length of every picture are added up too.
  The type this check produces is not settled here, and whether it is one
  part or two is left open.
- **`Material`** (a working name, not yet adopted) is what one document
  amounts to once the documents it depends on are in hand: every picture in
  it with its size and its length, and the renderings it holds.
- **`Rendering`** is one rendering of a checked document, ready to paint: a picture,
  the palettes that paint it, and the two settings that decide how a screen
  shows it, `timescale` and `repeat`.
- **`Frame`** is the caller's: a rectangle of pixels the caller allocates and
  hands to a rendering to be painted into. The crate never makes a frame the
  caller did not ask for.
- **`DocumentError`** is every failure the crate reports, from the text to
  the drawing: what went wrong, and where -- a position in a source, the path
  of the document it was found in, or both.

There is no part for a version, an item type or a palette: those are inside a
`Document`, reached through it, and are not handed to a caller on their own
until a caller needs them.

### The stages

A document is used in three stages, and each hands the next what it needs:

1. **Text to `Document`.** The text of one file is read and checked for
   everything one file can show, and for nothing that needs a second file:
   the header, the JSON, the members of every item, unknown keys, the one
   namespace and duplicate names, and the shape of `name@path`. A cycle among
   the names of this one document is found here. Nothing else is asked for:
   parsing takes the text and no other argument, so a document with `@path`
   parses the same way whether the other file exists or not.
2. **`Document` to what it needs.** The document says which documents it
   depends on, as paths, and nothing more: it does not read them and does not
   require them to have been read. This is what a caller collects before it
   reads anything else, and it is also what an editor asks while a person
   types.
3. **Documents together to a checked whole.** The document and the documents
   it depends on, gathered by the caller, are checked across files: every
   reference met, no cycle through a file, and every picture's size and
   length. What comes out is the document with nothing left open: its
   renderings, each with a size, a length, and what is needed to paint it.
4. **A name and a `Frame` to pixels.** One rendering is chosen by name and
   painted into a frame at a unit of its own length. The crate does not
   choose `main`: it lists the renderings it found and the caller picks. The
   same unit gives the same pixels every time, and a frame may be painted any
   number of times.

An editor is why the first stage stands alone: while a person types, the file
being edited is checked without reading the others, and only a frame asks for
the second stage. The stages are kept apart for that reason, and not only for
how the error messages read.

### What the composition keeps

- The crate does no I/O: not for the first document, and not for the ones
  it depends on. A document reaches the crate as text, and so does every
  document it names.
- The crate defines no trait for a caller to implement. What a document
  depends on is handed in as documents, which is what a caller has anyway
  once it has read them.
- A path is kept exactly as it was written. The crate does not read it as a
  path of the filesystem; it is a key that the caller and the crate agree
  on, so a caller may map it to a name of its own.
- Parsing does not depend on any other file, so a caller reads documents in
  whatever order it likes, and each one is checked on its own before the set
  is checked together.
- **A cycle through files is an error**, checked with the documents in hand:
  a document that, directly or through others, needs itself is rejected.
  Cycles within one document are found at parse time; the ones that cross
  files are found when the set is checked.
- A document that names a file that was not handed in is an error when the
  set is checked, and the error names the document it expected.
- A drawn frame is the caller's to keep, and what is drawn is clipped to it:
  a picture larger than the frame loses the part outside, and a smaller one
  leaves the rest as it was.
- Nothing is guessed: no rendering is picked by name, no colour is invented
  for a palette that sets none, and no default name is assumed.
- Errors are reported, not warned about: a document is read entirely or not
  at all, and a frame is drawn entirely or not at all.
- No error is a panic: every failure is a `DocumentError`, and the crate has
  no failure that says nothing.
- A `Frame` is
  [20261128-rfc-the-form-of-a-drawn-frame](20261128-rfc-the-form-of-a-drawn-frame.md):
  transparent until something paints it, and a rendering with no palette
  leaves its pixels as they are rather than guessing colours.
- How a `Document` lets its items be read -- the shape of one item and the
  way it is looked up -- is
  [20261128-rfc-the-shape-of-an-item](20261128-rfc-the-shape-of-an-item.md).
  An editor reads a document item by item, so a document is not opaque; what
  an item looks like is its own design, kept out of this one so that this one
  may speak of the parts and not their fields.

## Alternatives

**A visitor.** `Document::parse` gives an event stream rather than a
document, and the tool builds what it wants. Rejected: every caller would
rebuild the same item table and the same size and length arithmetic, and the
crate would read a file twice -- once to check it and once to draw it.

**A `Document` that holds the documents it reaches.** `name@path` lands
inside the document it was written in rather than in a document of its own,
so one `Document` stands for a group of files. Rejected: it hides the
reading of other files, and one file -- the one an editor is
editing -- is no longer a thing to be read on its own.

**A single call.** `build(source, dependencies, name, at) -> Frame` in one step.
Rejected as a convenience to add later, not as the API: the tool writes a
file and a person looks at it, and both want the same document parsed once
and drawn at many times, which one call cannot express.

**Reading the filesystem from the crate**, with a root directory the caller
passes. Rejected because it puts a policy in the library: what a relative
path means, and what an `@` in it means, is a decision the tool makes as it
is the one with a directory. It is also the case a caller may not have:
pixels and the documents behind them may come from somewhere that is not a
file.

**A `Loader` trait**, by which the crate asks the caller for the text behind
a path. Rejected: it is a trait of the crate's own for a caller to
implement, which a crate that does no I/O has no use for, and it makes the
crate the one that decides when a document is read. Documents handed in
beside the text keep both decisions outside: a caller that has read them
hands them over, and a caller that has not is the one that says so.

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

- How many stages are there? Four: a document is parsed, then says what it
  needs, then is checked with what it needs, then draws. Parsing is alone
  because an editor checks one file while it is typed; the second stage is
  alone because it is what a caller reads before it reads anything else.
- Does parsing take the documents it depends on? No: it takes only the text.
  A second argument would make parsing wait for other files, and an editor
  mid-typing would have nothing to show.
- Is a `Material` made from a `Document`, or does a `Document` hold it? From
  a `Document`: one document may be made into a material more than once.
- What is the type the check across documents produces, and is the name
  `Material` the one to keep? Not settled: the step is settled, the type it
  hands back is not.
- How is the set of documents handed to the check? As documents, not text.
  Whether they are a map from path to document or a list with the path on
  each is left to
  [20261128-rfc-the-shape-of-an-item](20261128-rfc-the-shape-of-an-item.md),
  which is where a reference and the path it writes are settled.
- Does `Document` own its text? No: the text is only needed at parse time,
  and keeping it would make a document a copy of the file rather than a table
  of items.
- Is a rendering looked up by name, or held as a value? By name: a document
  may hold any number of them, so a caller names the one it wants, and the
  name is what the stages pass along.
- May the check run twice on one document? Yes: a document holds what it was
  given, and the check reads nothing.

## Outcome
