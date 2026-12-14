# Plan: A name that carries the document it is written in

## Goal

`ItemName` holds the document it is written in (`path` and `local_name`)
and `ItemRef` is a newtype over it; a `Document` holds its own
`DocumentPath` and `parse` takes it; every reference is joined at parse, so
`check` takes no path argument; a document is written back by `Document`'s
JSON form with relative paths; and the tests cover the new shape. The RFC
[20261214-rfc-a-name-that-carries-the-document-it-is-written-in](20261214-rfc-a-name-that-carries-the-document-it-is-written-in.md)
is implemented, and the path RFC
[20261214-rfc-a-path-a-reference-is-read-against](20261214-rfc-a-path-a-reference-is-read-against.md)
is closed as met by this work.

## Steps

- [ ] Rebuild `ItemName` as `path` and `local_name`, and `ItemRef` as a
      newtype over it; the crate builds.
- [ ] Let `Document` hold its own path, and `Document::parse` take it; the
      crate builds.
- [ ] Join references at parse to the writing document's path, and make
      every walk ask by `ItemName` alone.
- [ ] Drop the path argument from `Document::check`, and make `Workspace`
      and its callers ask by `ItemName`.
- [ ] Write a document back from `Document`'s JSON form with paths relative
      to the document's own path; drop the JSON form of `ItemRef` and
      `ItemName`.
- [ ] Bring the tests to the new shape, including the round-trip test; the
      suite passes.
- [ ] Close the path RFC as met by this work, with an Outcome naming this
      plan.

## Notes

The RFC decides the shapes; this plan only puts them in an order. Whether
`ItemName::new` survives and how the tests make names are worked out while
the first step is done.

New shapes are written under `src/tmp/`, with the existing files left as
they are. When the shapes under `src/tmp/` are settled enough, they are
moved into `src/` and the crate switches to them.

## Outcome
