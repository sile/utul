# Plan: Implement references within one document

## Goal

The change of
[20270102-rfc-drop-references-to-other-documents](20270102-rfc-drop-references-to-other-documents.md)
is in the crate and in `SPEC.md`: a reference is a bare name in the
document that writes it, a name may contain `@`, and nothing in the format
reads another document. `SPEC.md`'s *Other documents* section is gone.
`cargo test --all` passes.

## Steps

- [x] `ItemName`: a name may contain `@` (`ItemName::new` can no longer fail,
and the test that refuses one goes). Read back a name written with `@`.
- [x] `ItemRef`: parsing no longer splits at `@`; a reference is a name in
  the document it is written in. Writing it is its local name.
- [x] `DocumentPath`: `join` and `relative_to` go, with their tests; then
  the type goes in the `Library` step below.
- [x] `ItemName` holds the name alone: the path it carries goes, since a
  name is in the document that reads it and no other document is named.
  `DocumentPath` goes with it, along with `ItemRef::path`,
  `Document::path`, the path argument of `Document::parse`,
  `Document::external_paths`, `Document::missing_external_paths`,
  `DocumentError::{Missing, DuplicatePath, NotFound}`, `Item::add_paths`
  and the path arguments of every `from_json_value` and `fmt_json_*`
  (the first part of the `Library` step below was done here so that the
  suite kept passing).
- [x] `SPEC.md`: remove *Other documents*, and the mentions of `name@path`
  in the item sections.
- [x] `Library` goes, and what it held moves to `Document`:
  - `src/library.rs` is deleted and `Library` is no longer exported;
  - `Document` takes the lookups: `get_item`, `resolve_item` (follows
    every `alias`), `resolve` (internal, from an `ItemRef`), and
    `resolve_picture_info`;
  - `Document::draw(&Rendering, Ticks)` takes `Library::draw`, and the
    same re-check is done against its own document;
  - `Document::check` takes no argument and says in its doc comment that
    it checks the document on its own (the missing-document step already
    went);
  - the tests in `src/library.rs` and `tests/library.rs` move to
    `Document` (those about a name, drawing and `resolve_picture_info`) or
    go (those about several documents).
  (`DocumentPath`, `Document::path`, the path argument of
  `Document::parse`, `Document::external_paths`,
  `Document::missing_external_paths` and `DocumentError::{Missing,
  DuplicatePath, NotFound}` already went with `ItemName`'s path.)
  The README doctest went along here, since the suite runs it and it
  could not be left calling `Library`; the rest of `README.md` is
  re-read in the step below.
- [x] `tests/check.rs`, `tests/document.rs` and the other tests that write
  `name@path` are rewritten for names in one document (the helpers that
  took a document's path -- `parse_in`, `unresolved_in`, `load(at, ...)`,
  `document(at, ...)` -- lost it, locals named `library` became `document`,
  and the test names that said a name with `@` is "in this document" say
  what the test holds: `@` is an ordinary character of a name).
- [x] `README.md` is rewritten for a `Document` without a path, and its
  doctest passes (the doctest was rewritten in the `Library` step since
  the suite runs it; nothing else in the README named a path or a
  library).
- [x] `SPEC.md`'s *A document* and the item sections are checked against
  the code (a name may contain `@`; nothing says another document is
  read; a document has no path). One line is added to *A document*: every
  name is resolved "only within that document: nothing in a document
  reads another file". `DocumentError::UnresolvedReference` said "which
  no document has" and its doc "an item no document defines"; they now
  say the item is not in the document.
- [x] Close the RFC.

## Notes

The RFC is one item, and this plan is the order to do it in rather than
six changes; the two places that shift are `Document` (its check now has
nothing outside it, and `Library`'s lookups and drawing are its own) and
`DocumentPath` (it was there for a name to carry, and a name no longer
carries one).

`Library` goes with the references to other documents: with no other
document to draw from, a dictionary of documents has nothing to hold, and
its `get_item`, `resolve_item`, `resolve`, `resolve_picture_info` and
draw are asked of the one `Document`. What `Library::draw` did to a
rendering handed in -- resolving it afresh, since a copy the caller
changed may name what no document has -- `Document::draw` does against
its own document.

`Document::check` is kept, now a check of the document on its own. Dropping
it, and validating during a parse instead, is a larger change and is left
to a step after this plan (see the `0.2` plan); nothing here narrows what
it checks beyond the references that go.

The items to read before writing the code: `src/item_ref.rs` (the parse of
`@`), `src/name.rs` (the refusal of `@`, and the path a name carries),
`src/library.rs` (`add`, `update`, `reaches`, `draw`, the lookups),
`src/document.rs` (`Missing`, `check`, `find`, `measure_item`, the walk in
`check_cycles`, and the path the document holds), `src/rendering.rs`,
`tests/library.rs` (most of it is about `name@path` and several documents,
and is rewritten or moved rather than deleted).

## Outcome

All steps are done; the RFC is closed with this plan. The commits are
listed in the RFC's `## Outcome`. `cargo test --all`, `cargo fmt --all --
--check` and `cargo clippy --all-targets --all-features -- -D warnings`
pass. `Library` and `DocumentPath` are gone, and a reference is a bare
name resolved in the document that writes it.
