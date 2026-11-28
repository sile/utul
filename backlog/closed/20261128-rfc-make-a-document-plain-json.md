# RFC: Make a document plain JSON

## Summary

A document is a JSON file: no comments, no trailing commas, nothing a JSON
reader does not read. `SPEC.md` and the README stop calling it JSONC, and the
`@path` in an example loses its `.jsonc` extension. A comment a person wants
to keep becomes a member of the item that needs it, added later by a proposal
of its own; nothing is added for it now.

## Motivation

A document is meant to be edited through a tool, and a tool reads a document
and writes it back. A comment is not data the tool can read: it has no name,
no type and no place in the item it sits next to. So a tool that writes a
document back has two choices, and both are paid by the file:

- it drops the comments, and every note a person wrote survives only until
the next save;
- it keeps them, and it now holds a second model of the file -- where each
comment was, and where it goes when an item moves -- which is a larger thing
to build than the drawing it was written for.

The freedom of comments costs on the reading side too. `SPEC.md` fixes
everything a document may say and makes an unknown key an error; comments
would need the same treatment (which markers, where they may sit, whether
nesting is allowed), and not one of those rules affects a single pixel.

The example the language is designed around is a shape that takes two
colours: a `tint` carries the name, a `palette` carries the colour, and an
`alias` gives a picture a second name standing for what it means. A document
without comments still says what it means, because every one of those
meaningful things has a name. What comments add is a way to say it without
naming it, which is the thing the rest of the format is built on avoiding.

## Design

- A document is read as JSON, RFC 8259. A `//` or `/* */` comment, an
  unquoted key, a single-quoted string and a trailing comma are all errors,
  as JSON has it. The crate reads the text with a JSON reader, `nojson`,
  whose own options are set to the strict reading.
- The file extension is not part of the format, but the examples in
  `SPEC.md` and the README name a document `.json`, since a reader opening
  one in an editor gets the editor's JSON support rather than with no
  highlighting.
- Code fences in `SPEC.md` change from `jsonc` to `json`.
- No comment substitute is added now: what a comment was saying moves into
  the prose around the example, since `SPEC.md` states every rule in prose
  already. A member for a note of a reader's own is
  `20261128-rfc-give-an-item-a-note`, which this RFC does not depend on: a
  document with no comment is a document whether or not a note member ever
  arrives.
- An item member for a note is left to a later proposal, named above. The
  format is at `0.1` and is not released, so such a member is an addition to
  a breaking-release format, not a break in a published one.

## Alternatives

**Keep JSONC and fix the comment rules.** Then a comment is part of the
format and every reader has to carry it: the position of each one, and what
a writer does with a comment in a place that no longer exists. A format that
reads comments and an editor that writes documents are two things, and the
first adds no picture either one can draw.

**Plain JSON plus a note member on every item.** This is where the question
of a note goes, but it is a separate question from the one this RFC asks --
which is what a comment is -- and it is proposed apart, in
`20261128-rfc-give-an-item-a-note`, so that a reader can turn one down
without turning down the other. Putting it
off costs nothing while no document is in the wild: the later proposal adds
it by editing `SPEC.md`, which is how every other item member arrived.

**Plain JSON and no note mechanism at all, ever.** Tempting while the
format is small, but the reason a note is wanted is real -- a document is
hand-written for a while before the tool exists -- and refusing to ever have
it is a promise that the format does not need to keep.

**A sidecar file holding the notes** (`scene.notes.json` next to
`scene.json`). Rejected: the two files go out of step, and the one a tool
reads is the one that does not hold the notes. What the notes say can go in
prose next to the document, like a test's expected values, when it is worth
keeping.

The answers found while this RFC was open:

- A file is plain JSON, and the extension is `.json` in the examples; a
  document read from memory or from standard input is the same document.
- A duplicate key is an error, so `SPEC.md` says so in *A document*.


## Open questions

- Does a `.json` document hold anything about its own extension? No: the
  extension is a habit of the filesystem and not a member of the format. A
  tool may also read a document from standard input or from memory.
- Is a duplicate key an error? Yes, and it already was: `SPEC.md` makes a
  duplicate name an error, and a JSON object with two of the same key is one
  the document cannot mean. A JSON reader that silently keeps the last one
  is what makes this worth saying; `nojson` must report it.
- When a note member is proposed, is it on every item? Not decided here;
  it is the other proposal's question.

## Outcome

Accepted. `SPEC.md` reads a document as plain JSON and says so in *A
document*, with the duplicate key rule; its examples are fenced as `json`
and a path in one of them names `common.json`; the README says JSON rather
than JSONC. Implemented by `Read a document as plain JSON`.
