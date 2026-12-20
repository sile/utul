# RFC: The public API of the crate

## Summary

Settle the parts `utul` hands its callers and what each one is for: a
`Document` that is one file and reads its items by name, the check that
reaches across files, the frame that comes back when a rendering is drawn,
and a `DocumentError` that says where it failed.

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
  is: parsing never waits for a second file. (It takes its own path, which
  is not a second file: a document knows its own path, as
  [20261214-rfc-a-name-that-carries-the-document-it-is-written-in](../closed/20261214-rfc-a-name-that-carries-the-document-it-is-written-in.md)
  settles.)
- **A painting** is what a caller asks a library for: a rendering, the turn
  to draw, and the frame that comes back. The rendering is had by name through
  `get_rendering`; the frame is drawn from the `&Rendering` it handed out.
  Everything that has to be added up for it is worked out while painting, and
  nothing is kept between two paintings. Two paintings of one document do the
  same arithmetic twice, on purpose: a picture is a few hundred pixels and the
  work is over in less than a frame, so nothing is cached before a measurement
  says a cache is needed.
- **A painting is of one turn.** This RFC settles the shape of one frame:
  the rendering, the turn, and the pixels. Which turn to show
  is given by the caller, and how a turn is worked out in seconds is
  [20261128-rfc-how-time-is-asked-for](../closed/20261128-rfc-how-time-is-asked-for.md)'s,
  as is whether the language should say a rendering is still or moving. A
  picture that is still is a picture whose length is one, so a still painting
  is not a special case of a moving one: it is the same call.
- **`Frame`** is what a painting makes: a rectangle of pixels the crate
  allocates and hands back, sized to the rendering's picture. A caller that
  wants one area of it keeps what it needs, and a caller that wants to draw
  into its own buffer is
  [20261128-rfc-the-form-of-a-drawn-frame](../closed/20261128-rfc-the-form-of-a-drawn-frame.md)'s
  to argue for.
- **A rendering** as a thing in a document -- a picture, the palettes that
  paint it, and `timescale` -- is a member of a document, and it is handed
  out by `get_rendering` as a `&Rendering`. It holds only what the document
  says: the shape of the picture it names is asked for on its own, so a
  rendering whose `item` was changed does not carry the shape of the old one.
  What one looks like is
  [20261128-rfc-the-shape-of-an-item](../closed/20261128-rfc-the-shape-of-an-item.md),
  which settles what an editor reads and edits.
- **`DocumentError`** is every failure the crate reports, from the text to
  the drawing: what went wrong, and where -- a position in a source, the path
  of the document it was found in, or both.

### The two calls

A caller finds a rendering in a library and asks it to draw that
rendering:

```rust
pub fn get_rendering(&self, name: &ItemName) -> Option<&Rendering>;

pub fn draw(
    &self,
    rendering: &Rendering,
    tick: Ticks,
) -> Result<Frame, DocumentError>;
```

The call was named `render` when this RFC was written; the rename to `draw`
is `20261220-rfc-rename-render-to-draw`, and the name is `draw` here.

`get_rendering` is the only way a `Rendering` is had, and it is had by
borrowing it out of the library, not as a copy: a rendering is an item of
a document, and the thing an editor changes is the same one the crate
paints from. It gives back `None` when the name is not there, or when the
name names something that is not a rendering, as `get` does for a document.
The caller decides what a name that is not a rendering means; the painting
call never sees it.

The rendering is named by `ItemName`, because a name carries the document it
is written in: the document is the name's own path, so no path is passed
beside it. This is what
[20261214-rfc-a-name-that-carries-the-document-it-is-written-in](../closed/20261214-rfc-a-name-that-carries-the-document-it-is-written-in.md)
settled; a document knows its own path, which overturns the *A `Document`
that knows its own path* rejection in *Alternatives* of this RFC.

`draw` takes the `&Rendering` that `get_rendering` handed out rather than
its name. A rendering is one item of the library; once a caller holds it,
there is nothing left to look up, and painting it needs no separate error
for a name that names something else. The caller gets the rendering through
`get_rendering`, handles `None` where the name is its own input, and passes
the result to `draw`. A test that wants to paint another rendering picks
it out with `get_rendering` and passes that one.

`&Rendering` is a shared reference but not a promise: it can be a copy the
caller changed after `get_rendering` handed it out, so `draw` does not take
its references to have been checked when the document was taken. It looks
up every name the rendering writes -- its `item`, and each of its
`palettes` -- the way `Document::check` does, and a name that is missing, a
cycle, or a reference that ends at the wrong kind of item is a
`DocumentError`. What is not redone is the check of the whole: a library
only holds documents that were checked against it, and a reference within
one of them is held to be sound.

It takes the tick because the crate holds no clock: which turn to draw is
the caller's to say. See
[20261128-rfc-how-time-is-asked-for](../closed/20261128-rfc-how-time-is-asked-for.md)
for why, and for why a still picture takes the same call.

It gives back `Result`, not `Frame`, because the drawing can fail: the tick
may be past the end of the picture ([`DocumentError::TickPastEnd`]), and a
rendering the caller changed may name what is not there or not a picture,
as above. The whole is already held together by the library, which only
takes documents that were checked against it, so `draw` never re-runs the
check of the whole. Every failure is a `DocumentError`.

### Resolving a reference

[20261214-rfc-how-a-name-is-told-apart-once-resolved](../closed/20261214-rfc-how-a-name-is-told-apart-once-resolved.md)
settles that two written names are the same item when they resolve to the
same item, with every `alias` followed first, and that the library is the
one place a written reference becomes a resolved one. The answer is the
item itself, with every `alias` followed:

```rust
impl Library {
    /// The item `reference` resolves to, with every `alias` followed, or
    /// `None` when a name along the way is not in the library.
    pub(crate) fn resolve<'a>(&'a self, reference: &ItemRef) -> Option<&'a Item>;
}
```

It is `pub(crate)`: a caller who holds a written reference wants the item
itself, from `Library::get_item`, and its name from `Item::name`; following
an alias chain is the crate's own need, when it compares references.

`Library::get_item` looks a name up as it is given and does not follow an
alias; `resolve` follows every alias from a reference as it is written to
the item at its end. It gives the item
rather than its name, so a caller that wants the item does not look it up a
second time; a caller that compares two of them compares their names. No
separate type is given to the resolved answer: `ResolvedRef` that was
proposed for this was dropped, because no operation takes a resolved name
where a written one would be wrong to pass, so the newtype would only repeat
`ItemName`'s own API.

### What a library resolves

[20261214-rfc-how-a-name-is-told-apart-once-resolved](../closed/20261214-rfc-how-a-name-is-told-apart-once-resolved.md)
settles that the library is the one place a written reference becomes the
item it names. `Library::resolve(&self, reference: &ItemRef) ->
Option<&Item>` looks the reference up in the document its own path
names and follows every `alias` to its end, every time it is asked; no index
is kept, because a picture is a few hundred pixels and resolving a reference
is a handful of lookups, so caching waits until a measurement says it is
needed. Everything that compares references -- a tint against the tints a
sprite is inside, a rendering's `palettes` against the palettes it names, a
placement against what it places -- resolves both sides through the library
and compares the names of the items it gives back.

There is no part for a version, an item type or a palette: those are inside a
`Document`, reached through it, and are not handed to a caller on their own
until a caller needs them.

### The stages

A document is used in three stages, and each hands the next what it needs:

1. **Text to `Document`.** The text of one file, with the path the document
   is written at, is read and checked for everything one file can show, and
   for nothing that needs a second file: the header, the JSON, the members
   of every item, unknown keys, the one namespace and duplicate names, and
   the shape of `name@path`. Nothing else is asked for:
   parsing takes the text and that one path and nothing else (a reference's
   path is joined against the document's own path as it is read), so a
   document with `@path` parses the same way whether the other file exists or
   not.
2. **`Document` to what it needs.** The document says which documents it
   depends on, as paths, and nothing more: it does not read them and does not
   require them to have been read. This is what a caller collects before it
   reads anything else, and it is also what an editor asks while a person
   types.
3. **A rendering to pixels.** The library, a rendering and a turn are given
   together, and a frame comes back. What an earlier step would have kept is
   worked out here and thrown away: every reference checked, every size added
   up. The crate does not choose `main`: the caller asks for its rendering by
   name through `get_rendering`, and `draw` takes the `&Rendering` it got.
   The same rendering at the same turn gives the same pixels every time, and
   a frame may be asked for any number of times.

A fourth thing stands beside the three, and not between them: **a check of
the whole** -- a `Document` and the documents it depends on, put together and
asked whether every name is defined, whether every pair of documents is free
of a cycle, and whether every size and length agrees. It takes a document and
the library it is put beside, and gives back nothing but whether it holds.
It is what a library applies as it takes a document -- `add`, `update`,
`add_item` and the rest -- so that what it holds is always held together, and
it is what a tool asks when a person saves. It is a call of its own rather
than a stage the growing steps must go through: parsing a document stays
possible with the others missing, which is the case an editor lives in.

Asking for a frame does not run the check of the whole again: a library
only takes documents that were checked against it, so what it holds is
already held together, and `draw` looks up only the references of the
rendering it is handed (and the tick).
What is repeated is arithmetic over a few hundred pixels, and a measurement,
not a guess, is what would change this.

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
- A path is the caller's key and is kept as the crate normalised it: a
  reference's path is joined against the document that wrote it when the
  document is parsed (the path RFC,
  [20261214-rfc-a-path-a-reference-is-read-against](../closed/20261214-rfc-a-path-a-reference-is-read-against.md)).
  The crate does not read it as a path of the filesystem, so a caller may
  map it to a name of its own.
- What is outside one document goes by **external** everywhere: the paths
  a document names are its `external_paths`, and the references that carry a
  path are the ones that point outside. One word for one idea, so a reader
  does not have to work out that "external" and "remote" are the same
  thing.
- Parsing does not depend on any other file, so a caller reads documents in
  whatever order it likes, and each one is checked on its own before anything
  is painted. A library then takes them bottom-up, and the check it applies
  as it takes each one is what holds the set together.
- **A cycle through files is an error**, checked with the documents in hand:
  a document that, directly or through others, needs itself is rejected.
  Every cycle, within one document or across files, is found by the check of
  the whole, which is the first step that has all the documents to look at.
  Parsing does not look for one, because a cycle may pass through a document
  that parsing has not been handed.
- A document that names a file that was not handed in is an error of the
  check of the whole, so it is reported when the library takes a document
  that names it, and the error names the document it expected.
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
later; the shape of a painting does not forbid one. What a library keeps is
not this: it keeps documents that were each checked as they were taken, and
the arithmetic of a picture's shape is still redone on every `draw`.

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

**A frame the crate makes for you**, `renderer.draw(at) -> Frame`, so the
caller cannot pick the area or reuse a buffer. Rejected: drawing into a frame
the caller made is the same number of lines, and a screen drawing one frame
per tick reuses the buffer instead of allocating one per tick.

**A `Document` that reads itself**, with a `Document::load(path)` that takes a
file path. Rejected in Motivation: it decides what a path means for every
caller, and a document may not be in a file at all.

**A `Document` that knows its own path**, holding the path it was read from
beside its items. Rejected here: a document's text and the path it sits at
change for different reasons -- the same text is written at one path and
edited before it is saved at another -- so a document that holds both cannot
be the one value an editor hands around while a person types. **This
rejection was overturned later:**
[20261214-rfc-a-name-that-carries-the-document-it-is-written-in](../closed/20261214-rfc-a-name-that-carries-the-document-it-is-written-in.md)
made a document hold its own path, because a name that carries its document
has to be joined against that path when the document is parsed, and the path
is also the key the library holds the document under. So `Document::parse`
takes the path with the text, and every document has one.

**A checked document as a type of its own**, `check` returning a value that
is the only thing a painting takes, so that a caller cannot paint what was
never checked. Rejected: what holds a promise about being checked is the
library, which takes no document it could not check, so a checked type
would add a second promise over the same documents. Every painting is
painted from a library, so every painting is painted from documents that
held when they were taken.

**Telling errors apart at the type level**, a type per item, or a generic
`DocumentError<T>`. Rejected while `0.1` is designed: every rule is still
moving, and one error type that says where is rewritten without a caller
noticing, where a type hierarchy is a change to every match arm.

## Open questions

- Does a rendering say whether it is still or moving? A document does not,
  today: a rendering names a picture, and the picture's length is one or it
  is more. Whether that is enough -- for a caller, and for an editor that
  should show which renderings move -- is
  [20261128-rfc-how-time-is-asked-for](../closed/20261128-rfc-how-time-is-asked-for.md),
  since it is time either way.
- How many stages are there? Three: a document is parsed, then says what it
  needs, then is painted with what it needs. Parsing is alone because an
  editor checks one file while it is typed; the second stage is alone
  because it is what a caller reads before it reads anything else.
- Is there a checked form of a document, kept between paintings? The
  library is one: it takes no document it could not check against what it
  holds. What it keeps is that each document holds, not the sizes and lengths
  worked out from them, which a `draw` redoes every time. Caching those is
  what a measurement would ask for, and no measurement has been taken yet.
- Does parsing take the documents it depends on? No: it takes only the text
  and the document's own path. A document argument would make parsing wait
  for other files, and an editor mid-typing would have nothing to show.
- Is the check of the whole a stage between parsing and painting, or a call
  of its own? A call of its own, and the condition under which a library
  takes a document. Keeping it apart from parsing lets a caller ask for the
  check when a person saves, without asking for a frame, and keeping it out
  of `draw` keeps a painting from doing the whole arithmetic again on every
  turn.
- Does a frame lean on the check having been called first? On the check of
  the whole, yes, but not on the caller having called it: a library only
  takes documents that were checked against it, so the check is already
  behind every document a frame is painted from. `draw` adds no check of
  the whole of its own; it looks up the rendering's own references and
  checks the tick it is handed. So no failure is reachable by forgetting a
  step -- the step cannot be forgotten, because the library makes it a
  condition of taking a document.
- What does the check of the whole take, and does it need a path for the
  document it checks? A document and the library it is put beside. No path
  is passed beside the document: the document's own path is the key the
  library holds it under and the path its names are joined to, so a second
  path argument could disagree with it. A library is a value that keeps a
  promise about what it holds, and checking is a question about a document,
  so `Document::check` is a call of the document against a library the
  document is not (yet) in.
- Does parsing find a cycle among the names of one document? No: a document
  this one refers to by path may be part of the same cycle, and parsing has
  not been handed it. Every cycle is found by the check of the whole, which
  is the first place with the documents to look at.
- How is the set of documents handed to a painting? As documents, not text,
  and as a value of the crate's own rather than a collection of the
  caller's: `Library`, in
  [20261209-rfc-the-set-of-documents](../closed/20261209-rfc-the-set-of-documents.md).
- Does `Document` own its text? No: the text is only needed at parse time,
  and keeping it would make a document a copy of the file rather than a table
  of items.
- Does `Document` know the path it was read from? Yes, since
  [20261214-rfc-a-name-that-carries-the-document-it-is-written-in](../closed/20261214-rfc-a-name-that-carries-the-document-it-is-written-in.md):
  parsing takes the path with the text and the document keeps it, because
  every name it holds is joined to that path and the join has to happen
  somewhere. An editor that has no path for a document yet still needs one to
  parse it; a document's path is its key in the library, so the two cannot
  disagree.
- Is a rendering looked up by name, or held as a value? Looked up by name
  through `get_rendering`, which hands out a `&Rendering` for an editor to
  read, and the same `&Rendering` is what `draw` takes: the caller asks
  for a rendering by name, gets it, and paints that.
- Why does `draw` hand back the frame rather than draw into one the caller
  made? Because a frame is what the caller wants and what a screen shows;
  drawing into a buffer the caller made is argued for in
  [20261128-rfc-the-form-of-a-drawn-frame](../closed/20261128-rfc-the-form-of-a-drawn-frame.md).
  What is settled here is only that the call is named `draw`, takes the
  rendering and the turn, and fails with `DocumentError`.
- May one document be painted twice? Yes, and the second painting does the
  same arithmetic again. Nothing read is read again: a document holds what it
  was given.

## Outcome

The RFC is accepted as amended: `Library::draw(&self, rendering: &Rendering,
tick: Ticks) -> Result<Frame, DocumentError>` is the call that turns a
rendering and a turn into a `Frame` (renamed from `render` by
`20261220-rfc-rename-render-to-draw`), taking the `&Rendering` that
`get_rendering` handed out. `draw` looks up every reference the rendering
makes, so a `&Rendering` the caller changed is reported as a
`DocumentError` rather than assumed checked; what it does not redo is the
check of the whole. The other parts of the RFC stand as written: `Document`
is one file and does no I/O, `Library` is the set of documents a caller
hands in, `Frame` is allocated by the crate, and `DocumentError` is every
failure.
