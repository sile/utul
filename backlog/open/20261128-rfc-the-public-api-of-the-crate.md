# RFC: The public API of the crate

## Summary

Settle the parts `utul` hands its callers and what each one is for: a
`Document` that is one file and reads its items by name, the check that
reaches across files, the frame the caller makes and asks a document to paint
into, and a `DocumentError` that says where it failed.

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
- **A painting** is what a caller asks a document for: a document, the
  documents it depends on, the name of one rendering, and the frame that
  comes back. Everything that has to be added up for it is worked out while
  painting, and nothing is kept between two paintings. Two paintings of one
  document do the same arithmetic twice, on purpose: a picture is a few
  hundred pixels and the work is over in less than a frame, so nothing is
  cached before a measurement says a cache is needed.
- **A painting is of a still picture.** This RFC settles the shape of one
  frame, drawn once: the document, the rendering, and the pixels. What a
  picture that lasts several turns does -- which turn to show, how a turn
  passes, what `timescale` does to it, and whether it goes round and round
  -- is time, and time is
  [20261128-rfc-how-time-is-asked-for](20261128-rfc-how-time-is-asked-for.md).
  A picture that is still is a picture whose length is one, so a still
  painting is not a special case of a moving one: it is the same call.
- **`Frame`** is what a painting makes: a rectangle of pixels the crate
  allocates and hands back, sized to the rendering's picture. A caller that
  wants one area of it keeps what it needs, and a caller that wants to draw
  into its own buffer is
  [20261128-rfc-the-form-of-a-drawn-frame](../closed/20261128-rfc-the-form-of-a-drawn-frame.md)'s
  to argue for.
- **A rendering** as a thing in a document -- a picture, the palettes that
  paint it, and `timescale` -- is a member of a document and is read
  through it. Whether the crate hands one out as a value of its own is
  [20261128-rfc-the-shape-of-an-item](../closed/20261128-rfc-the-shape-of-an-item.md),
  which settles what an editor reads and edits.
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
   namespace and duplicate names, and the shape of `name@path`. Nothing else
   is asked for:
   parsing takes the text and no other argument, so a document with `@path`
   parses the same way whether the other file exists or not.
2. **`Document` to what it needs.** The document says which documents it
   depends on, as paths, and nothing more: it does not read them and does not
   require them to have been read. This is what a caller collects before it
   reads anything else, and it is also what an editor asks while a person
   types.
3. **A name to pixels.** The document, the documents it depends on and the
   name of one rendering are given together, and a frame comes back. What an
   earlier step would have kept is worked out here and thrown away: every
   reference checked, every size added up. The crate does not choose `main`:
   it lists the renderings it found and the caller picks. The same document
   gives the same pixels every time, and a frame may be asked for any number
   of times.

A fourth thing stands beside the three, and not between them: **a check of
the whole** -- a `Document` and the documents it depends on, put together and
asked whether every name is defined, whether every pair of documents is free
of a cycle, and whether every size and length agrees. It takes what a frame
takes and gives back nothing but whether it holds, so it is what a tool asks
when a person saves and what an editor asks once the files it is next to are
known. It is a call of its own rather than a stage the growing steps must go
through: parsing a document stays possible with the others missing, which is
the case an editor lives in.

Asking for a frame runs the same check and then paints. It is done twice on
purpose: a frame may be asked for by a caller that never called the check,
so the frame does not lean on a step somebody else was to have taken. What is
repeated is arithmetic over a few hundred pixels, and a measurement, not a
guess, is what would change this.

An editor is why the first stage stands alone: while a person types, the file
being edited is checked without reading the others, and only a frame asks for
the others. The stages are kept apart for that reason, and not only for how
the error messages read.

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
- What is outside one document goes by **external** everywhere: an item in
  another document is `ItemRef::External`, and the paths a document names
  are its `external_paths`. One word for one idea, so a reader does not have
  to work out that "external" and "remote" are the same thing.
- Parsing does not depend on any other file, so a caller reads documents in
  whatever order it likes, and each one is checked on its own before anything
  is painted.
- **A cycle through files is an error**, checked with the documents in hand:
  a document that, directly or through others, needs itself is rejected.
  Every cycle, within one document or across files, is found by the check of
  the whole, which is the first step that has all the documents to look at.
  Parsing does not look for one, because a cycle may pass through a document
  that parsing has not been handed.
- A document that names a file that was not handed in is an error of the
  check of the whole, so it is reported by the check itself and by a frame,
  and the error names the document it expected.
- A frame is as big as the drawing, and no bigger: there is no frame to
  clip into, so nothing is cut off and nothing is left over.
- Nothing is guessed: no rendering is picked by name, no colour is invented
  for a palette that sets none, and no default name is assumed.
- Errors are reported, not warned about: a document is read entirely or not
  at all, and a frame is drawn entirely or not at all.
- No error is a panic: every failure is a `DocumentError`, and the crate has
  no failure that says nothing.
- A `Frame` is
  [20261128-rfc-the-form-of-a-drawn-frame](../closed/20261128-rfc-the-form-of-a-drawn-frame.md):
  transparent until something paints it, and a rendering with no palette
  leaves its pixels as they are rather than guessing colours.
- How a `Document` lets its items be read -- the shape of one item and the
  way it is looked up -- is
  [20261128-rfc-the-shape-of-an-item](../closed/20261128-rfc-the-shape-of-an-item.md).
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

**A single call.** `build(source, dependencies, name, at) -> Frame` in one
step. Rejected as a convenience to add later, not as the API: the tool writes
a file and a person looks at it, and both want a document checked as it is
typed and painted at many times, which one call cannot express.

**A checked document kept between paintings**, a type built once and painted
from many times. Rejected for now: it is a part, a lifetime, and a rule about
when it may be made, in exchange for arithmetic that a picture of a few
hundred pixels does not make worth the space. A measurement can ask for it
later; the shape of a painting does not forbid one.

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

**A `Document` that knows its own path**, holding the path it was read from
beside its items. Rejected: a document's text and the path it sits at change
for different reasons -- the same text is written at one path and edited
before it is saved at another -- so a document that holds both cannot be the
one value an editor hands around while a person types. The path belongs to
the edge between two documents, which is what a reference already says, and
whoever reads the files is the one that knows it: a caller that wants the
path on each document says so with a type of its own, `(path, document)` or a
map from path to document.

**A checked document as a type of its own**, `check` returning a value that
is the only thing a painting takes, so that a caller cannot paint what was
never checked. Rejected for now: it holds what the check found between two
paintings, which this RFC decided against until a measurement asks for it,
and it brings a lifetime where the documents it borrows outlive it. The
check stays a call that gives back nothing but whether it holds; the same
logic moves inside such a type if a measurement ever asks for it.

**Telling errors apart at the type level**, a type per item, or a generic
`DocumentError<T>`. Rejected while `0.1` is designed: every rule is still
moving, and one error type that says where is rewritten without a caller
noticing, where a type hierarchy is a change to every match arm.

## Open questions

- Does a rendering say whether it is still or moving? A document does not,
  today: a rendering names a picture, and the picture's length is one or it
  is more. Whether that is enough -- for a caller, and for an editor that
  should show which renderings move -- is
  [20261128-rfc-how-time-is-asked-for](20261128-rfc-how-time-is-asked-for.md),
  since it is time either way.
- How many stages are there? Three: a document is parsed, then says what it
  needs, then is painted with what it needs. Parsing is alone because an
  editor checks one file while it is typed; the second stage is alone
  because it is what a caller reads before it reads anything else.
- Is there a checked form of a document, kept between paintings? No: what
  the check finds is worked out inside the painting and thrown away. Keeping
  it is what a measurement would ask for, and no measurement has been taken
  yet.
- Does parsing take the documents it depends on? No: it takes only the text.
  A second argument would make parsing wait for other files, and an editor
  mid-typing would have nothing to show.
- Is the check of the whole a stage between parsing and painting, or a call
  of its own? A call of its own. A stage would be one a painting has to go
  through, and painting already checks; keeping it apart lets a caller ask
  for the check when a person saves, without asking for a frame.
- Does a frame lean on the check having been called first? No: asking for a
  frame runs the check itself and then paints, so a caller that never called
  the check gets the same answer, and no failure is reachable by forgetting a
  step.
- What does the check of the whole take, and does it need a path for the
  document it checks? A document and the workspace it is put beside, and no
  path: an editor checks the file a person is typing, which has no path yet
  and is not added anywhere. A workspace is a value that keeps a promise
  about what it holds, and checking is a question about a document, so a
  workspace does not check documents of its own.
- Does parsing find a cycle among the names of one document? No: a document
  this one refers to by path may be part of the same cycle, and parsing has
  not been handed it. Every cycle is found by the check of the whole, which
  is the first place with the documents to look at.
- How is the set of documents handed to a painting? As documents, not text,
  and as a value of the crate's own rather than a collection of the
  caller's: `Workspace`, in
  [20261209-rfc-the-set-of-documents](20261209-rfc-the-set-of-documents.md).
- Does `Document` own its text? No: the text is only needed at parse time,
  and keeping it would make a document a copy of the file rather than a table
  of items.
- Does `Document` know the path it was read from? No: parsing takes the text
  and nothing else, and a path is a name the caller and the crate agree on,
  not something the items of a document hold. A reference already says the
  path it reaches through, from the document that writes it, so no other
  place is needed for it. A caller that wants a path kept beside a document
  keeps the two together itself, which also lets an editor check a document
  that has no path yet.
- Is a rendering looked up by name, or held as a value? By name: a document
  may hold any number of them, so a caller names the one it wants, and the
  name is what the stages pass along.
- May one document be painted twice? Yes, and the second painting does the
  same arithmetic again. Nothing read is read again: a document holds what it
  was given.

## Outcome
