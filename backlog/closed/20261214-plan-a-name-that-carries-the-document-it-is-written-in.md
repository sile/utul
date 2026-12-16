# Plan: A name that carries the document it is written in

## Goal

`ItemName` holds the document it is written in (`path` and `local_name`)
and `ItemRef` is a newtype over it; a `Document` holds its own
`DocumentPath` and `parse` takes it; every reference is joined at parse, so
`check` takes no path argument; a document is written back by `Document`'s
JSON form with relative paths; and the tests cover the new shape. The RFC `20261214-rfc-a-name-that-carries-the-document-it-is-written-in`
is implemented, and the path RFC
[20261214-rfc-a-path-a-reference-is-read-against](../closed/20261214-rfc-a-path-a-reference-is-read-against.md)
is closed as met by this work.

## Steps

- [x] Rebuild `ItemName` as `path` and `local_name`, and `ItemRef` as a
      newtype over it, under `src/tmp/`; the crate builds.
- [x] Under `src/tmp/`, bring the item types to the new `ItemName` and
      `ItemRef`: the types that hold a reference and `Item`; the crate
      builds.
- [x] Under `src/tmp/`, let `Document` hold its own path, and
      `Document::parse` take it; the crate builds.
- [x] Under `src/tmp/`, join references at parse to the writing
      document's path, and make every walk ask by `ItemName` alone.
- [x] Under `src/tmp/`, drop the path argument from `Document::check`,
      and make `Workspace` and its callers ask by `ItemName`.
- [x] Under `src/tmp/`, write a document back from `Document`'s JSON form
      with paths relative to the document's own path; drop the JSON form
      of `ItemRef` and `ItemName`.
- [x] Under `src/tmp/`, write an `ItemName` as `local_name@path` in
      `Display`, and have `ItemRef` delegate its `Display` to it.
- [x] Move the shapes under `src/tmp/` into `src/` and switch the crate to
      them.
- [x] Bring the tests to the new shape, including the round-trip test; the
      suite passes.
- [ ] Close the path RFC as met by this work, with an Outcome naming this
      plan.

## Notes

The RFC decides the shapes; this plan only puts them in an order. Whether
`ItemName::new` survives and how the tests make names are worked out while
the first step is done.

New shapes are written under `src/tmp/`, with the existing files left as
they are. When the shapes under `src/tmp/` are settled enough, they are
moved into `src/` and the crate switches to them. A shape that stands on
its own, such as `DocumentPath`, is not copied into `src/tmp/`; it is
changed in place and reached from there.

## Outcome

Every step is done. `src/tmp/` is gone and its shapes are in `src/`:
`ItemName` holds `path` and `local_name`, `ItemRef` is a newtype over
`ItemName`, a `Document` holds its own path and `parse` takes it,
references are joined at parse, and every walk asks by `ItemName` alone.
The tests pass, and the item reference round-trip test writes a document
back from `Document`'s JSON form with relative paths.

What the steps did not say and was settled while doing them: a document
is put in the workspace while it is checked, so that the names it writes
in itself resolve; it is taken out again when the check fails. The path RFC
`20261214-rfc-a-path-a-reference-is-read-against` is closed as met by
this work.
