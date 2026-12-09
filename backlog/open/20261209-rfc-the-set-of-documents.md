# RFC: The set of documents

## Summary

Settle the value that holds the documents one document is used with: a set a
caller fills one document at a time, which refuses a document that does not
fit what is already in it. It is what a check of the whole and a frame are
given, kept as a thing of the crate's own, so that the crate hands neither a
`BTreeMap` nor anything else of the caller's own to a caller.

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

- **The set** is one value holding documents by path: one `DocumentPath`
  names at most one `Document`, and a path is the key both for finding one
  and for saying a document was added twice. How the paths are held is the
  crate's choice and is not part of what a caller sees.
- **Adding** takes a path and a document, and either takes both or neither. A
  document that is refused leaves the set as it was.
- **The set keeps its promise**: every name a document in it uses is defined,
  every path it names is in the set, and no document in it reaches itself.

### Why the order is the caller's

A cycle through documents is an error, so the work of adding one document is
the work of what it reaches, and not of everything already in the set.
Nothing grows to the square of the set: a document is added after the
documents it names, what it names is then found, and the only question left
is whether the document itself is right.

That is what makes adding the moment to check. The price is that the order
matters: a caller adds the documents nothing depends on first and works
upwards. It is the order a caller already needs, since it cannot read a
document before it knows which paths that document names.

### What a refused add tells the caller

A document is refused for two kinds of reason, and a caller must tell them
apart:

- **Paths that are not in the set yet.** Nothing is wrong; the caller reads
  those documents, adds them, and adds this one again. All the missing paths
  are named at once, so one answer is one trip to the filesystem rather than
  one per path.
- **A document that is wrong on its own, or a path already in the set.** No
  further reading changes either, so the caller stops.

The first is a state a caller passes through on the way to a filled set, and
the second is a failure. They are told apart in the type of the error, so
that a caller can loop on the first and give up on the second without
reading a message.

### Checking a document that is not in the set

An editor checks the file a person is typing, before the others are read and
before the result is saved anywhere. So the check is also a call on one
document, given the set as it stands, and a document need not be added to be
checked.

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

**Checking nothing while the set is built**, with every rule looked at when a
frame is asked for. Rejected: it is what the map does today, and the point of
a set of the crate's own is to be able to say something as it is filled.

**A set that checks everything again on every add.** Rejected: the cost is
the square of the set for nothing, since a cycle is an error and what an
added document reaches is all there is left to look at.

## Open questions

- What is the set called? `Documents` says what it holds and reads plainly,
  but it is a plural noun where the crate has nouns like `Sprite` and
  `Palette`; `Library`, `Workspace` and `Corpus` are the alternatives. The
  design does not turn on the name.
- Does adding a document that is already in the set, unchanged, succeed? No:
  a path names one document, and adding it twice is a mistake in the caller.
- May a document in the set be replaced, or taken back out? Not in this
  design: a set only grows, and an editor that changes a file makes a new set
  or checks the new document against the old one. Nothing in the API needs
  more yet.
- What do the two kinds of refusal look like as a type? One error that holds
  either the missing paths or the failure, or a result whose failure names
  which of the two it is; the second is expected, since a caller must loop on
  one and stop on the other.

## Outcome
