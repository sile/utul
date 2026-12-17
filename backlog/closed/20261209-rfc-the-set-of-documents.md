# RFC: The set of documents

## Summary

Settle the value that holds the documents one document is used with: a
`Library` a caller fills one document at a time, which refuses a document
that does not fit what is already in it. It is what a check of the whole and
a frame are given, kept as a thing of the crate's own, so that the crate
hands neither a `BTreeMap` nor anything else of the caller's own to a
caller.

## Motivation

`20261128-rfc-the-public-api-of-the-crate` settled three stages and a check
of the whole beside them: a document is parsed, says which paths it names,
and then is either checked or painted together with the documents behind
those paths. What none of that settled is how those other documents are
handed over.

Handing over a map of the caller's own -- `&BTreeMap<DocumentPath,
Document>` -- works, but it is a type the crate does not own appearing in the
crate's signature. It fixes the collection, the key and the value for every
caller, and it says nothing about whether the map holds what it should: a map
is made by anyone, in any order, with anything in it, and the crate would
find out only when it looked. A caller that builds one wrong has no answer
until the moment it asks for a frame.

A set of the crate's own can say more, and say it earlier. Adding a document
can be the moment it is checked: whether its names are defined, whether what
it names is already there, and whether it leads back to itself. A set that
holds only documents that passed is a set a frame can be given without the
frame first having to wonder what it was handed.

## Design

### The parts

- **`Library`** is one value holding documents by path: one
  `DocumentPath` names at most one `Document`, and a path is the key both for
  finding one and for saying a document was added twice. How the paths are
  held is the crate's choice and is not part of what a caller sees. A
  document knows its own path -- it holds it and is read at it -- so the
  library keeps no path beside a document: a document is found by the path
  it holds itself. Each document in it has been checked against what the
  library held when it was taken.
- **The methods**:
  - `Library::new()` makes an empty one, with nothing in it and nothing
    wrong with it.
  - `Library::add(&mut self, document: Document) -> Result<(), DocumentError>`
    adds one at the path the document holds, and either takes it or leaves
    the library as it was: a document that is refused leaves the library
    as it was. The failure is a `DocumentError` like every other failure of the
    crate, and that it is a list of paths rather than a document that failed
    is one more thing that error says (see Open questions, since the shape
    of `DocumentError` is not settled yet).
  - `Library::get(&self, path: &DocumentPath) -> Option<&Document>` reads
    one back by the path it was added under, and nothing else is handed out:
    a library cannot be walked, so the way documents are held cannot leak
    into what a caller can do with it.
  - `Library::get_item(&self, name: &ItemName) -> Option<&Item>` reads one
    item back. A name carries the document it is written in, so the name
    says which document to look in and no path is passed beside it.
  - The library changes one document or one item at a time, and each call
    either takes the change whole or leaves the library as it was. `add`
    and `get` above are the library as this RFC first drew it; what changes
    a document already in the library is
    [20261210-rfc-replacing-a-document-in-a-workspace](../closed/20261210-rfc-replacing-a-document-in-a-workspace.md)
    and
    [20261212-rfc-item-unit-methods-on-a-workspace](../closed/20261212-rfc-item-unit-methods-on-a-workspace.md),
    which settle `update` (now `Library::update`), `add_item`, `update_item`
    and `remove_item`. The names in those RFCs are left as written; the
    type they speak of was renamed to `Library` by
    [20261211-rfc-rename-workspace-to-library](../closed/20261211-rfc-rename-workspace-to-library.md).
  - `Document::check(&self, library: &Library) -> Result<(),
    DocumentError>` is the check of the whole, asked about this document: it
    looks at every name the document and the documents it reaches use,
    every cycle through them, and every size and length they add up to, and
    gives back nothing but whether it holds. It is what an editor asks while
    a person types and what `add` asks before a document joins a library.
  - `Document::missing_external_paths<'a>(&'a self, library: &'a
    Library) -> impl Iterator<Item = &'a DocumentPath> + 'a` lists the
    paths the document names that the library does not hold, worked out
    the same way `add` works them out. It is a method of the document, beside
    `external_paths`, and its name says so: the same paths, minus what the
    library holds. It gives back an iterator rather than a `Vec`, as
    `external_paths` does, so a caller that wants a `Vec` collects one and a
    caller that only counts or copies names does not pay for one. It is a
    question about the document rather than about what the library holds,
    and `add` asks the same question before it looks at anything else.
- **What a refused add says**: the paths that are not in the library yet,
  all of them at once, or what the check of the whole would have said about
  the document, or that the path is already in the library. Which of the
  three it is can be read from the `DocumentError`; that the failure is a
  `DocumentError` and not a type of its own is because no document is
  handed back and nothing is kept, so a type of its own would add a name
  and no information.
- **What a refused change says**: `add_item`, `update_item` and
  `remove_item` give back what `update` does, and the path they are given
  is a path of the library rather than one a document holds.
- **The library keeps its promise**: every name a document in it uses is
  defined, every path it names is in it, and no document in it reaches
  itself.

### Why the order is the caller's

A cycle through documents is an error, so the work of adding one document is
the work of what it reaches, and not of everything already in the library.
Nothing grows to the square of the library: a document is added after the
documents it names, what it names is then found, and the only question left
is whether the document itself is right.

That is what makes adding the moment to check. The price is that the order
matters: a caller adds the documents nothing depends on first and works
upwards. It is the order a caller already needs, since it cannot read a
document before it knows which paths that document names.

### What a refused add tells the caller

A document is refused for two kinds of reason, and a caller must tell them
apart:

- **Paths that are not in the library yet.** Nothing is wrong; the caller
  reads those documents, adds them, and adds this one again. All the missing
  paths are named at once, so one answer is one trip to the filesystem rather
  than one per path.
- **A document that is wrong on its own, or a path already in the
  library.** No further reading changes either, so the caller stops.

The first is a state a caller passes through on the way to a filled
library, and the second is a failure. They are told apart in the type of
the error, so that a caller can loop on the first and give up on the second
without reading a message.

### A document that is not added yet

An editor has a document that is not in the library: the file a person is
typing, which is not saved anywhere. It is still read at a path -- a
`Document` holds the path it is read at, and every name it writes is joined
to that path at parse -- so the same text edited before it is saved is read
again at whatever path it is saved to. Two questions can be asked about it,
and they are not the same question.

- **Are the documents it names here yet?** That is
  `Document::missing_external_paths`, and it is what a caller asks before it
  reads anything: the answer is a list of paths to fetch. It is also the
  whole of what `add` asks before it looks at the document, so a caller that
  is about to add it need not ask at all.
- **Is the document itself right?** That is `Document::check(&self,
  library: &Library)`, which is the check of the whole with the document
  it asks about first. It takes no separate path for the document: the
  document carries the path it was read at. An editor asks it while a
  person types, and a library is the right thing to pass: nothing
  is added, so a document with the same path as one already there is still
  checked rather than refused for the wrong reason.

So `check` is a method of the document, beside `missing_external_paths` and
`external_paths`, and not of the library: every question above is one
about the document, the library is only what the answer is measured
against, and nothing is added, so no document changes hands.

## Alternatives

**A map of the caller's**, `&BTreeMap<DocumentPath, Document>`, passed to the
check and to a frame. Rejected: the crate does not own the type it asks for,
and nothing is checked as the map is built, so a caller learns of a mistake
only when a frame is asked for.

**A slice of pairs**, `&[(DocumentPath, Document)]`. Rejected: a path written
twice in it is a mistake the crate must look for, and finding a path means
walking the slice.

**A document that holds the documents it reaches**, so that adding one reads
the ones it names on the way. Rejected by `20261128-rfc-the-public-api-of-the-crate`:
a document is one file, and the crate does not read files.

**Checking nothing while the library is built**, with every rule looked at
when a frame is asked for. Rejected: it is what the map does today, and the
point of a library of the crate's own is to be able to say something as it
is filled.

**A library that checks everything again on every add.** Rejected: the
cost is the square of the library for nothing, since a cycle is an error
and what an added document reaches is all there is left to look at.

**An error type of its own for adding**, `DocumentAddError`, with the
missing paths in one variant and the failure in another. Rejected: the type
of the failure a caller must tell apart is the variant it is, and the name
around it is one more name to change while the crate is at `0.1`. `add`
fails with a `DocumentError`, like everything else in the crate.

**Checking a document as a method of the library**, `Library::check`,
beside `add`. Rejected: it is `Document::check` with the arguments swapped,
and a check is about the document rather than the library it is put
beside -- a library that checked documents it does not hold would have to
say what it does with the one it does.

**Listing a document's missing paths as a method of the library**,
`Library::missing(&document)`. Rejected for the same reason: the paths are
the document's own, `external_paths` already says them, and a library
answers only by holding one or not. A question asked of the library would
have to be "which of what this document names are you not holding", which
is the difference of two sets the caller can already ask about.

**A library that can be walked**, with `iter()` beside `get()`. Rejected
for now: no caller named a use for it, and handing out the documents one by
one would fix the order they come in, which is the crate's choice while
nobody reads it. Adding it later changes no method that exists.

**Adding by replacing**, so that a path already in the library takes the
new document instead of refusing it. Not done by `add` in this RFC, and not
rejected for good either: an editor changing one file is the case that wants
it, and
[20261210-rfc-replacing-a-document-in-a-workspace](../closed/20261210-rfc-replacing-a-document-in-a-workspace.md)
settles it as `update`, which takes the new document at a path the library
already holds and checks again every document that reaches it. `add` still
refuses a path added twice: a path names one document, and adding it twice
is a mistake in the caller. `remove` is not added by either; an item is
taken out of a document by `remove_item`, while a whole document is never
taken out of the library.

## Open questions

- Is `Library` the name? Yes: it is the one place a tool already has, a
  set of files that go together, and it is a singular noun like `Sprite` and
  `Palette`. `Documents` is a plural noun and reads like a `Vec`; `Library`
  and `Corpus` say a collection made to be shared or studied, which is wider
  than one project's documents.
- Does adding a document that is already in the library, unchanged,
  succeed? No: a path names one document, and adding it twice is a mistake
  in the caller.
- May a document in the library be replaced, or taken back out? This
  design let the library only grow, and left both open. Replacing is now
  `Library::update`, taken up in
  [20261210-rfc-replacing-a-document-in-a-workspace](../closed/20261210-rfc-replacing-a-document-in-a-workspace.md),
  which answers it by replacing whole or not at all and checking again every
  document that reaches the replaced one; changing one item of a document it
  holds is `add_item`, `update_item` and `remove_item` of
  [20261212-rfc-item-unit-methods-on-a-workspace](../closed/20261212-rfc-item-unit-methods-on-a-workspace.md).
  Taking a whole document back out is not added: `remove_item` takes one
  item out of a document, and a document that is no longer wanted is one the
  library is no longer built with.
- Is there a `DocumentAddError` of its own? No: `add` gives back a
  `DocumentError`, like every other failure of the crate. The variant name
  is cheap to change while the crate is at `0.1`, and the type around it is
  not what a caller needs to loop on the missing paths: what they need is to
  tell a list of paths from a failure and from a path already there, and
  that is a variant each in one error type.
- Is `DocumentError` the right thing for `add` to give back? The public API
  says every failure of the crate is one, and this follows it rather than
  adding a second type for a third thing that fails. Its shape is left to
  the implementation: what a list of paths has to look like inside a
  `DocumentError`, and whether a failure with no document that failed sits
  beside the ones that have one, is written when the error is written. It is
  not a question a caller can see until then, and what this RFC asks for is
  only which calls fail with it.
- What is the failure of `add` at a path the library already holds, and of
  `update` at a path it does not? `DocumentError::DuplicatePath { path }` and
  `DocumentError::NotFound { path }`, beside the missing paths of
  `DocumentError::Missing { paths: Vec<DocumentPath> }`. All three sit in the
  one error type, and each is a variant a caller can match on without
  reading a message.
- What does `Library::get_item` take? An `ItemName` alone: a name carries
  the document it is written in (its `path`), so the name says which
  document to look in. A reference is a name as well, so a `&ItemName`
  answers for both. `Library::get_picture_info` is beside it and asks the
  same question of a name.
- Does an error carry a document? No, and that is a rule worth keeping:
  a `DocumentError` says where the failure was -- the document path, the
  item, the index -- and never hands the document or the item back. What
  it names is an `ItemName` or an `ItemRef`, and a name prints the document
  it is written in with the local name (`red@shared.json`), so an error
  still says which document it was found in. An error is looked at for a
  message and matched for a variant; a caller that wants the value it
  handed in already has it, since `add` takes the
  document by value and the caller can keep what it needs before calling.
  Adding a document back into the error would make the error the owner of
  the value, and a caller that only prints it would carry a whole document
  around for nothing.
- Is `missing_external_paths` worth having beside `external_paths` and
  `Library::get`? Yes: every caller that fills a library writes the same
  filter, and the crate already works it out inside `add`, so a convenience
  that cannot disagree with `add` is worth the one method.
- Does `missing_external_paths` give back the paths as they are written in
  the document, or as paths that key the library? They are the same thing:
  a reference written in a document is read against the document's own
  path and joined at parse, so the path a document names is a root-relative
  `DocumentPath` -- the same value a document holds as its own path and is
  filed under in the library, not the spelling as authored. The iterator
  hands out `&DocumentPath` and nothing owned is needed.
- How long does what `missing_external_paths` gives back tie the two
  arguments together? For as long as the answer lives, which is why both
  take the same `'a`: an iterator that outlived the library it was told to
  skip would have to give back paths of its own or borrow an owned copy of
  the paths it skips. A caller that wants to outlive both collects into a
  `Vec<DocumentPath>` itself.
- Does the crate check a document that is not in a library? Yes, and it is
  `Document::check(&self, library)`, which is the check of the whole with
  the document first and no path for it. A method of the document and not of
  the library, for the same reason `missing_external_paths` is: the
  questions are about the document, the library is what they are measured
  against, and nothing is added, so no document changes hands.

## Outcome

Implemented as this RFC first drew it: a `Library` of the crate's own,
filled one document at a time and checked as each is taken, holding the
promise that every name its documents use is defined, every path they name
is in it, and no document in it reaches itself. `Document::check` and
`Document::missing_external_paths` are methods of the document, and the
missing paths are worked out by the same filter `add` uses, so the two
cannot disagree.

What the implementation changed, and what came after this RFC:

- A document knows its own path, so `add` takes a document with no path
  beside it, and `Library::get_item` takes an `ItemName` alone.
- `update`, `add_item`, `update_item` and `remove_item` were added by the
two RFCs this one links to, so a library no longer only grows.
- The failures `add` and `update` give back are `DocumentError::Missing`,
  `DuplicatePath` and `NotFound`.
- The type was renamed from `Workspace` to `Library`.
