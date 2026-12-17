# RFC: Rename `Workspace` to `Library`

## Summary

Rename the type that holds the documents one document names from `Workspace`
to `Library`. Nothing else changes: the methods, their signatures and the
check they run stay as they are, and the file `src/workspace.rs` moves to
`src/library.rs`.

## Motivation

The word *workspace* suggests the whole of somebody's work in progress: the
files an editor has open, drafts, the state between two saves. Today's type
holds none of that. It holds documents that have already been read, complete
and checked, and its only job is to answer "is there a document at this path".
A reader who meets `Workspace` in a signature will expect the first meaning
and find the second, and the crate's own documentation then has to spend a
sentence saying what the type is not.

A concrete case: an editor wants to hold a document the user is halfway
through typing, which parses and fails, beside the documents it names. What
that editor needs is a place for documents that could not be read and for an
error beside each; a `Document` cannot be made without parsing well, so the
editor keeps that itself, and hands the `Library` only what was read. Calling
the second one a workspace is what makes a reader think it can hold the
first.

The word *library* says a collection of what can be consulted, one by one,
by name, and nothing about how it was made.

## Design

- `struct Library` replaces `struct Workspace`, and `src/library.rs`
  replaces `src/workspace.rs`.
- `Library::new()`, `Library::add(path, document) -> Result<(), DocumentError>`,
  and `Library::get(&path) -> Option<&Document>` keep their signatures, their
  behavior and the all-or-nothing rule of `add`.
- `Document::missing_external_paths` takes a `&Library`, and
  `Document::check` takes a `&Library`. The lifetime the iterator is tied to
  stays as it is.
- The re-export from `lib.rs` renames with it, and the name `Library` appears
  in the crate's documentation wherever `Workspace` does today.
- A variable of this type is called a `library` in the documentation, so that
  the type and the variable do not read as the same word twice.

## Alternatives

**`Workspace`, left as it is.** The word brings in a meaning the type does
not have, and a reader has to be told it, every time. The type is small and
new, so the cost of the word is paid now or paid in every reading after.

**`Store` or `Registry`.** Turned down: both say how the type is used (put,
look up) and nothing about what is held. A reader of `utul::Store` has to be
told it holds documents.

**`Documents`.** It says exactly what the type holds, and is the answer a
reader gives first. It reads badly in the place the type appears most:
`check(&self, documents: &Documents)`, and `missing_external_paths`, which
returns the paths, reads as if it returned documents.

**`Corpus`.** It carries the right meaning, a collection that is consulted,
but it is the word of a different field and reads as if the type were larger
than it is.

**`Items` or `Collection`.** A collection of documents is not a collection of
items, and `Collection` says nothing about what is collected.

## Open questions

None.

## Decisions

- The rename is kept: the type is called `Library`.
- The question of `Workspace` against `Library` was weighed again, since the
type has `add`, `update`, `remove_item`, `add_item` and `update_item` and so
is a place to work in, not only a place to read from. The deciding use is the
one that reads: a caller more often refers to documents by name than edits
them one item at a time.
- The word `Workspace` is left free for a later type that holds documents
  not yet checked, such as a document an editor is halfway through typing,
  beside the error it failed with. That need may or may not arrive; if it
  does, `Workspace` is the name it takes.

## Outcome

The rename is done. `src/library.rs` holds `struct Library` and the type is
re-exported from `lib.rs` as `utul::Library`. The methods, their signatures
and the all-or-nothing rule of `add` are unchanged; the file `tests/workspace.rs`
is now `tests/library.rs`, and the word `library` is used in the crate's
documentation and in the open RFCs in place of `workspace`. The error messages
that read `the workspace does not hold` now read `the library does not hold`.
The word `Workspace` is used nowhere in the crate; it is left free for a
type that holds documents not yet checked.
