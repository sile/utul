# RFC: A name that carries the document it is written in

## Summary

A document keeps a name as the plain text an item was defined under --
`main`, `red` -- and separately keeps the path of a reference as written in
the referring document. Every step that asks whether two references mean the
same item, or which document a reference lands in, has to carry the referring
document's path beside the name and join the two before it can compare or
look one up. This RFC makes the name an item is known by the name joined
once to the path of the document it was written in, so the joined form *is*
the name, and every comparison and look-up becomes a comparison and look-up
of that one value.

The specification does not change. What a reference means is exactly what
[20261214-rfc-a-path-a-reference-is-read-against](../closed/20261214-rfc-a-path-a-reference-is-read-against.md)
says -- a path read against the document that writes it. This RFC changes
how the implementation carries that rule, so the code is simple enough to
follow.

## Motivation

The code keeps two things for what the language calls one. An item is
defined under an `ItemName`, a plain string with no `@`. A reference is
`ItemRef::Local(ItemName)` or `ItemRef::External { name, path }`, and the
document a reference lands in is glued on inside the variant. A document
keeps no path of its own, and the workspace keeps documents under the paths
they were handed in at, so a reference inside a document has no way to know
which document it is in: `ItemRef::Local` does not say whether it means this
document's `red` or a `red` in a document one directory up, and nothing can
tell without the path of the writing document in hand.

That split scatters the work. Every place that asks "does this reference
exist?" has to (a) ask whether it is external, (b) if so, join the path,
(c) ask the workspace, and (d) if local, ask the document's own namespace --
and all four are written by hand on each walk, so a walk over a palette, an
alias, a tile, a frame, an item and a placement all repeat them, and each
repeat is a place the rule can slip and a place a bug can hide. The same
split blocks the question
`20261214-rfc-how-a-name-is-told-apart-once-resolved` asks: whether two references to the same tint are the same mark. The answer
needs the resolved pair of document and name, which a plain `ItemName`
cannot spell. `red@shared.json` written in `x.json` and `red` written in
`shared.json` both mean `shared.json`'s `red`, yet stored as a
`Local("red")` and an `External { name: "red", path: "shared.json" }` the
two values are not equal, and no ordinary comparison sees them as the same.

The same shape is what the author pays for in another program, `pras`: an
item name on its own, a reference as a name plus a path, and every
resolution step joining them by hand. This RFC is the form the author wants
to write once, here, and be done with.

## Design

At parse time an item's name is joined to the path of the document that
writes it. The path of the writing document is always in hand when a
document is parsed -- the caller hands the text and the path to `parse`, and
that path is the one the workspace holds the document under
([20261214-rfc-a-path-a-reference-is-read-against](../closed/20261214-rfc-a-path-a-reference-is-read-against.md))
-- so the join happens once, at `parse`, and never again.

A document therefore holds its own path, which the public API RFC decided it
would not:

```rust
impl Document {
    /// Reads a document written at `path`.
    pub fn parse(path: DocumentPath, text: &str) -> Result<Self, DocumentError>;

    /// The path the document is written at.
    pub fn path(&self) -> &DocumentPath;
}
```

`ItemName` keeps the document it sits in inside the name:

```rust
/// An item in a workspace: the name an item is written under, in the
/// document it is written in.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ItemName {
    path: DocumentPath,
    local_name: String,
}

impl ItemName {
    /// The document the item is written in.
    pub fn path(&self) -> &DocumentPath;

    /// The name the item is written under, in its document.
    pub fn local_name(&self) -> &str;
}
```

The field is `local_name` rather than `name` so that it does not read as the
same thing as `ItemName`; the field is `path` because it is a
`DocumentPath`. There is no `as_str`: a `ItemName` no longer has one string
that is the name, and a bare name on its own is never what the crate means
by an item -- it is `local_name` of a document, not an item, so nothing is
given a method that hands the bare part out alone. Two `ItemName`s are equal
exactly when they name the same item:

- A name written in a document is that name in that document: `red` in
  `x.json` is `ItemName { path: x.json, local_name: "red" }`.
- A reference is joined to the writing document's directory, exactly as the
  path RFC says: `red@shared.json` in `x.json` is
  `ItemName { path: shared.json, local_name: "red" }`, and `red` in
  `shared.json` is the same value, so the two parse to equal `ItemName`s.
  `red@shared.json` in `d/e/bar.json` is `d/e/shared.json`'s `red`, which is
  the same name as `red` written in `d/e/shared.json`.

`ItemRef` stays, as a newtype over `ItemName` -- the reference to an item,
as `ClassName` is the name of a class:

```rust
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ItemRef(ItemName);
```

`ItemRef` no longer says whether the reference was local or external: `ItemName`
already carries the document, so a reference and a name cannot disagree
about whether the item is in the document being read.

`ItemName` carries the document in every place, so its text form (`Display`)
writes the path too: `red@shared.json`, not the bare `red` that the
definition used to print. An item name is a name with the document it is
written in, and a message naming it is clearer with the document in it. The
JSON text leaves the path out when the item is in the same document, which is
only because writing it there says nothing the reader does not already know
-- the path is omitted in the text, not missing from the name. `ItemRef` is a
newtype over `ItemName` and prints the same way, by delegating to it.

The document's JSON text is unchanged: `red` and `red@shared.json` are read
and written the same as before. The spelling as written is not kept -- a
path written as `@baz.json` in `d/e/bar.json` and one written as
`@d/e/baz.json` from the root are the same reference, and the one written
back is the relative path from the writing document's directory (`baz.json`),
which is what the specification's rule makes it. Writing out is done by
`Document`'s JSON form, which holds its own path and makes the relative path;
neither `ItemRef` nor `ItemName` has a JSON form of its own, since neither
can be written without the document it is written in.

The consequence is that `Document::check`, whose path argument the path RFC
adds, does not need that argument: an item's `ItemName` already carries the
document it is in, so asking the workspace for `name.path()` is enough. If
the path RFC lands first, its `check(&self, path, workspace)` is what this
RFC then simplifies to `check(&self, workspace)`. `Workspace::get` and
`reaches` still take a `DocumentPath` and still walk documents by path; what
changes is that the walk over items uses `ItemName` alone to say which
document it is asking about.

## Alternatives

**Keep the plain `ItemName` and pass the writing document's path to every
step that needs it.** This is the shape
[20261214-rfc-a-path-a-reference-is-read-against](../closed/20261214-rfc-a-path-a-reference-is-read-against.md)
proposes. Turned down because it pushes the join into every walk that asks a
reference question: the same join is written by hand on each of a palette,
an alias, a tile, a frame, an item and a placement, no two of which have to
remember the same rule. One join at parse is simpler than many joins on
every walk.

**Keep the written spelling on `ItemRef`**, so that a document is written
back exactly as it was read. Turned down because the text a document is
written as does not depend on how it was written: a path read against the
writing document normalises to one place, and normalising it keeps the
document the same after a round trip. Keeping the spelling would make two
spellings of one reference not equal, which is the very equality this RFC is
about.

**Hold each document's own path as a field on `Document` only**, without
putting it into `ItemName`. That would let a reference join without an
argument. Turned down because the join would still happen at every walk
reading `Document::path`, rather than at parse; the path belongs in the
`ItemName`s, which are exactly the values whose meaning depends on where the
document is.

The order the work is done in is the plan
[20261214-plan-a-name-that-carries-the-document-it-is-written-in](../closed/20261214-plan-a-name-that-carries-the-document-it-is-written-in.md).

## Open questions

- Is `red@shared.json` in `x.json` and `red` in `shared.json` the same
  `ItemName`? Yes: both name `shared.json`'s `red`, so both are the same
  `ItemName`, and `PartialEq` says so with no extra step. That is exactly
  the identity
  `20261214-rfc-how-a-name-is-told-apart-once-resolved` is asking for, and with this RFC it falls out of equality.
- Must an alias be followed before two `ItemName`s are compared? Yes, for a
  tint or anything else that asks whether two references are the same mark:
  an alias of `red` named `crimson` is a different `ItemName` from `red`, and
  the resolved-name RFC says following the alias to its final target is what
  makes them the same. The `ItemName` is the key the walk starts from; the
  walk itself is the workspace's.
- Does the round-trip still hold? Yes: `ItemRef` no longer keeps the written
  spelling, and the writer makes the relative path from the writing
  document's path; a document written back reads as the same document. The
  round-trip test lives with the item tests, and the test that a reference is
  written back as it was read is rewritten to say what a reference writes
  back to.
- Does the document inside `ItemName` ever leave the crate? No: `path()` and
  `local_name()` are the accessors, and nothing new is published beyond
  those.

## Outcome

Implemented by the plan
[20261214-plan-a-name-that-carries-the-document-it-is-written-in](../closed/20261214-plan-a-name-that-carries-the-document-it-is-written-in.md),
in `src/`: `ItemName` holds `path` and `local_name`, `ItemRef` is a newtype
over it, a `Document` holds its own path and `parse` takes it, references
are joined at parse, and every walk asks by `ItemName` alone. `check` takes
no path argument, and the document is written back by `Document`'s JSON
form with relative paths. `ItemName` prints `local_name@path` and `ItemRef`
delegates to it.

One thing the design did not spell out was settled while implementing: a
document is put in the workspace while it is checked, so the names it
writes in itself resolve, and it is taken out again when the check fails.
