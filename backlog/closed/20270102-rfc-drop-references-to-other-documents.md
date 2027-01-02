# RFC: Drop references to other documents

## Summary

The format drops the `name@path` reference, and with it everything the
format has for a document seen from outside. A reference is a bare name in
the document that writes it. A document is one file that stands on its own:
no other file is read to draw it. This is one of the changes
[20270102-rfc-simplify-the-format-in-version-0-2](20270102-rfc-simplify-the-format-in-version-0-2.md)
names, and the shape of the rest is that RFC's business.

## Motivation

A reference may name an item in another document, by putting `@` and a path
after the name. The plain case is easy to state: a composition reaches into
`common.json` and places a sprite from there. But the plain case is not the
cost. What the feature costs is paid every time a reference is read, not
only when one is used:

- A path is relative to the document that writes it, and an absolute path or
  one starting with `./` or `../` is an error. A reference is read at run time
  from a file, so a checker has to read the file's directory and refuse a path
  outside it; without a filesystem, as in a crate that only parses and
  validates, the path cannot be checked at all.
- The two documents have separate namespaces, and the document that reaches
  in sees every item of the other while its inner references stay in its own
  namespace. A library has to hold more than one document, load them by the
  path a reference carries, recognize the same document reached by two
  references, and refuse a cycle that goes through files.
- A name may now carry `@` and a path wherever it is written, so every
  reference in every item kind has to speak about it, and every error has to
  say which document failed.

For a drawing format that is a lot of machinery. What it is for is reuse
across files: a sprite defined once in a shared file and placed by many
documents. That use is real for a program, where a value is used by many
modules and a change should reach all of them. A picture is not used that
way. A sprite is placed in a few compositions of one picture, and a picture
is copied far less often than a function is called. When two pictures want
the same sprite, copying the item into the second document is as good as a
reference -- a few lines of JSON -- and it is often better: the second
picture is free to adjust the copy without changing the first, which is what
an artist does anyway. There is no need for a change to propagate everywhere;
someone who wants it copies again.

The cost also falls on the tools around the format. A document that is a
single file is opened, edited and drawn on its own; a viewer has no search
path to know, an editor has no other file to save next to the one being
edited, and a check is what the file says and nothing behind it.

## Design

A reference is a bare name in the document that writes it. `name@path` is
gone, and a name may contain `@`; there is no rule about the character any
more.

- The rules for another document go: the path relative to the writing
  document and the ban on absolute and `./`/`../` paths, the separate
  namespaces and the visibility of every item from outside, the identity of
  a document reached twice, and the refusal of a document that refers to
  itself through files.
- A name may contain `@`. With no other document to refer to, `@` is an
  ordinary character of a name, so `red@shared.json` is the name of an item
  defined in this document; a reference to it that is not defined is an
  unknown name like any other.
- The rule "a name never contains `@`" goes. A document written for the old
  format that has `name@path` where it means a reference names an item that
  is not defined, which is an error as it is for any missing name. (A
  document in the old format that writes `name@path` as a definition is a
  name with an `@` in it, and is read as that name.)
- Wherever an item may be referred to by name -- `item` of a `composition`'s
  placement, of an `effect`, of a `timeline`'s frame, of a `rendering`; a
  cell of a `tilemap`'s `tiles`; `tint` of a `palette`'s element; the
  `item` of an `alias` and of a `rendering`'s `palettes` -- the name is in
  this document.
- `SPEC.md`'s *Other documents* section is removed, and the mentions of
  `name@path` in the item sections go with it.
- `Library` goes with the other documents: a dictionary of documents held
  nothing once a document stopped naming another. Its lookups, its
  `resolve_picture_info` and its draw move to `Document`. `DocumentPath`
  goes too, and so does the path a `Document::parse` took.

## Alternatives

**Keep `name@path` and simplify the path rule instead.** The path is not
where the cost is: the separate namespaces, the visibility, the loaded
set and the cross-file cycle remain however the path is written.

**Drop the path and keep references by a name a library resolves.** The
library would decide what a name outside the document means, so a document
would still not stand on its own and the two namespaces would still have to
be told apart.

**Reuse by a registry or an import list.** An explicit list of files a
document draws from is the same machinery with a name, and it binds every
document to the set of files it was written against. Copying the item is
the reuse with no binding at all.

## Open questions

- None. `@` is no longer special, so a reference to a name containing it is
  resolved like any other name, and an error is the ordinary error for a name
  that is not defined.

## Outcome

Done, in the order of
[20270102-plan-implement-references-within-one-document](../closed/20270102-plan-implement-references-within-one-document.md):

- `b0ce74a` — `ItemName::new` no longer fails on `@`; a name may contain
  any character, and one with `@` is read and written back as it is.
- `ae72d29` — `ItemRef` parses a reference as a bare name (no split at
  `@`) and writes it as its local name.
- `07a12fc` — `DocumentPath::join` and `relative_to` go.
- `f2807ab` — a name holds the name alone: `ItemName` loses the path it
  carried, `DocumentPath` and `ItemRef::path` go, `Document::path` and the
  path argument of `Document::parse` go, `Document::external_paths`,
  `Document::missing_external_paths`, `DocumentError::{Missing,
  DuplicatePath, NotFound}` and `Item::add_paths` go, and every
  `from_json_value`/`fmt_json_*` loses its path argument.
- `596cff8` — `SPEC.md` loses *Other documents* and the `name@path`
  descriptions.
- `f2e9aa7` — `Library` is deleted and what it held moves to `Document`:
  `get_item`, `resolve_item` (follows every alias), `resolve` (internal,
  from an `ItemRef`), `resolve_picture_info` and `draw`, the last
  re-resolving the rendering it is given against its own document.
  `Document::check` takes no argument and checks the document on its own.
- `758db1d` — the tests that still took a document's path or called it a
  library are rewritten for names in one document.
- `ecebf15` — `SPEC.md`'s *A document* says names are resolved only
  within the document, and the wording of
  `DocumentError::UnresolvedReference` no longer speaks of other
  documents.
- `19403ae` — `ItemName::local_name` is renamed `as_str`; with no path in
  a name, "local" no longer says anything.
