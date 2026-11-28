# RFC: Give an item a note

## Summary

A document is plain JSON and has no comments (see
[20261128-rfc-make-a-document-plain-json](../closed/20261128-rfc-make-a-document-plain-json.md)).
This RFC gives a note a place to live in the data: a `note` member, a
string, on every item. Nothing reads it -- not the drawing, not the size, not
the time -- and a document with a note draws exactly as the same document
with the note removed.

## Motivation

Without comments, a hand-written document has nowhere to say why an item is
there. Two examples from the language's own design:

- a `sprite` whose cells look like a mistake until a reader knows what shape
they are part of;
- a `tint` whose name is not the colour it will become, because the colour
  belongs to a palette in another document.

Neither is a rule and neither is a name. The first is a sentence about the
picture, the second a sentence about a choice, and both are what a comment
was for. A note in the data is read by the tool that writes the document
back, and it is the same kind of thing as the document: a string in an item,
not text between items.

## Design

Every item but the version header may carry a `note`. So can an element of
`items`, `frames`, `colors` or `ops`, which is an object too:

```json
{"type": "sprite", "name": "cat-tail", "note": "the tail the dark tint marks",
 "pixels": ["⬛⬛"]}
```

- The member is `note`, a string, optional. An empty string is allowed and
  means nothing.
- It is a member like any other, so it is checked like any other: a `note`
  that is not a string is an error, and a key that is not `note` is an error
  as `SPEC.md` already says.
- Nothing in the language reads it. It is not drawn, it does not enter a
  `palette`'s matching, it does not enter a `tint`, and it is not part of any
  name.
- It is not on the header, which holds `utul` and nothing else.
- An element of `items`, `frames`, `colors` or `ops` holds a `note` under
  its own rules, which name every key the element has; this RFC says the
  member exists, and each of those sections gains it.
- A tile of a `tilemap` is a name, not an object, so a tile has no note. A
  tile that needs one is a picture of its own with a name, which is the same
  rule for a note as for everything else: the thing has a name and the note
  is on it.
- A tool that rewrites a document keeps it, because it is a member like
  `name` and `pixels`: no separate model of the file is needed.

## Alternatives

**A comment, as JSONC has it.** Rejected in the proposal above: a comment is
not a member, so a writer has to model it apart from the item.

**No note at all.** The current state, and the one the other proposal
proposes. It is rejected here only because hand-writing is real and the
member is cheap; if the note turns out to be written by nobody, this RFC can
be turned down without changing anything else.

**A note per document, not per item.** A `{"type": "document", ...}` item
holding a title and a description. Rejected: it is one more item kind whose
only job is metadata, and the item that needs the note is not the document.

**A `description` at the top of `SPEC.md`'s list of members, for `sprite`
only.** Rejected as a special case: the same need exists for a `tint`, a
`composition`, and a `palette`.

## Open questions

- Is a note a single string or a list of strings? A single string: a note
  with lines may use `\n`, and a list would be a second thing to validate
  for no gain.
- May two documents that are the same apart from a note be compared as equal?
  Yes for drawing, no for the text: the note is in the text and not in the
  picture, and comparing the text compares the note.
- Does the note take part in the painting order like a class does? No: a
  palette cannot match on it, so it cannot affect a pixel. If a match on a
  note is ever wanted, that is a new key on a palette element, not a change
to this member.

## Outcome
