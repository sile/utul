# Plan: Implement references within one document

## Goal

The change of
[20270102-rfc-drop-references-to-other-documents](20270102-rfc-drop-references-to-other-documents.md)
is in the crate and in `SPEC.md`: a reference is a bare name in the
document that writes it, a name may contain `@`, and nothing in the format
reads another document. `SPEC.md`'s *Other documents* section is gone.
`cargo test --all` passes.

## Steps

- [ ] `ItemName`: a name may contain `@` (`ItemName::new` can no longer fail,
and the test that refuses one goes). Read back a name written with `@`.
- [ ] `ItemRef`: parsing no longer splits at `@`; a reference is a name in
  the document it is written in. Writing it is its local name.
- [ ] `DocumentPath`: `join` and `relative_to` go, with their tests.
- [ ] `SPEC.md`: remove *Other documents*, and the mentions of `name@path`
  in the item sections.
- [ ] `Library` and `Document`:
  - `missing_external_paths` and `DocumentError::Missing` go;
  - `Library::update` no longer checks documents that reach the path,
    and `reaches` goes;
  - `Document::check` drops the missing-document step, resolves names in
    its own document only (`library.get_item` no longer takes a path from
    the name), and says in its doc comment that it checks a document on its
    own;
  - the tests in `src/library.rs` and `tests/library.rs` that depend on
    other-document references go or are rewritten.
- [ ] `tests/check.rs`, `tests/document.rs` and the other tests that write
  `name@path` are rewritten for names in one document.
- [ ] `SPEC.md`'s *A document* and the item sections are checked against
  the code (a name may contain `@`; nothing says another document is
  read).
- [ ] Close the RFC.

## Notes

The RFC is one item, and this plan is the order to do it in rather than
six changes; the two places that shift are `Library` (no longer loads
another document, and `update` no longer rechecks the documents that
reached a path) and the timing of the document's check (a document is
checked against nothing outside it, so `Document::check` is a check of its
own).

What the format still holds outside a document is `Library::draw(
&rendering)`: a `rendering` names a picture in its document, and the
caller hands it in. That is a separate change (the `0.2` plan's `rendering`
step), and nothing here removes it.

The items to read before writing the code: `src/item_ref.rs` (the parse of
`@`), `src/name.rs` (the refusal of `@`), `src/library.rs` (`add`,
`update`, `reaches`), `src/document.rs` (`Missing`, `check`, `find`, and
the walk in `check_cycles`), and `tests/library.rs` (most of it is about
`name@path` and has to be rewritten rather than deleted).

## Outcome
