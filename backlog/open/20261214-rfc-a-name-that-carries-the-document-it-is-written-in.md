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
[20261214-rfc-a-path-a-reference-is-read-against](20261214-rfc-a-path-a-reference-is-read-against.md)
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
[20261214-rfc-how-a-name-is-told-apart-once-resolved](20261214-rfc-how-a-name-is-told-apart-once-resolved.md)
asks: whether two references to the same tint are the same mark. The answer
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
([20261214-rfc-a-path-a-reference-is-read-against](20261214-rfc-a-path-a-reference-is-read-against.md))
-- so the join happens once, at `parse`, and never again.

The type is a name with the document it sits in:

```rust
/// An item in a workspace: the name an item is written under, in the
/// document it is written in.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ItemName(String);
```

In this crate the joined form is held as one string, `path/name` with the
leading `@` left as the separator the writer uses, or as the bare name when
the item is in the document being parsed. Either way the value is a name
that, on its own, says which document it is in, and two `ItemName`s are
equal exactly when they name the same item:

- A name written in the document being parsed is that name: `red` in
  `x.json` is `red`.
- A reference is joined to the writing document's directory, exactly as the
  path RFC says: `red@shared.json` in `x.json` is `shared.json`'s `red`, and
  `red` in `shared.json` is the same name, so the two parse to equal
  `ItemName`s. `red@shared.json` in `d/e/bar.json` is `d/e/shared.json`'s
  `red`, which is the same name as `red` written in `d/e/shared.json`.

The namespace of a document is a set of `ItemName`s (its own items, with no
`@`), and a reference to another document is a `ItemName` with the joined
`@path` part. `ItemRef` is kept only as the spelling the writer needs: what
the document reads and writes back is still `red` and `red@shared.json`, and
the writer rebuilds the spelling from the `ItemName` and the writing
document's path.

The consequence is that `Document::check`, whose path argument the path RFC
adds, does not need that argument: an item's `ItemName` already carries the
document it is in, so asking the workspace for `name.document()` is enough.
If the path RFC lands first, its `check(&self, path, workspace)` is what
this RFC then simplifies to `check(&self, workspace)`. `Workspace::get` and
`reaches` still take a `DocumentPath` and still walk documents by path; what
changes is that the walk over items uses `ItemName` alone to say which
document it is asking about.

## Alternatives

**Keep the plain `ItemName` and pass the writing document's path to every
step that needs it.** This is the shape
[20261214-rfc-a-path-a-reference-is-read-against](20261214-rfc-a-path-a-reference-is-read-against.md)
proposes. Turned down because it pushes the join into every walk that asks a
reference question: the same join is written by hand on each of a palette,
an alias, a tile, a frame, an item and a placement, no two of which have to
remember the same rule. One join at parse is simpler than many joins on
every walk.

**Make one type hold the name and the path, and drop the two spellings.**
This would merge the name and the reference into one value at the written
level. Turned down because the writer's form is part of the language -- `red`
and `red@shared.json` are written differently in a document and a document
written back keeps the form the writer chose -- so the spelling survives in
whatever the writer writes from, even if the name and the reference resolve
to one `ItemName`.

**Hold each document's own path as a field on `Document`.** That would let a
reference join without an argument. Turned down for the reason the path RFC
turns it down: an editor holds a document while a person types, before it is
saved at any path, so a `Document` that holds its path cannot be carried
across a save to a new path. The path belongs in the `ItemName`s, which are
rebuilt at each parse and are exactly the values whose meaning depends on
where the document is.

## Open questions

- Is `red@shared.json` in `x.json` and `red` in `shared.json` the same
  `ItemName`? Yes: both name `shared.json`'s `red`, so both are the same
  `ItemName`, and `PartialEq` says so with no extra step. That is exactly
  the identity
  [20261214-rfc-how-a-name-is-told-apart-once-resolved](20261214-rfc-how-a-name-is-told-apart-once-resolved.md)
  is asking for, and with this RFC it falls out of equality.
- Must an alias be followed before two `ItemName`s are compared? Yes, for a
  tint or anything else that asks whether two references are the same mark:
  an alias of `red` named `crimson` is a different `ItemName` from `red`, and
  the resolved-name RFC says following the alias to its final target is what
  makes them the same. The `ItemName` is the key the walk starts from; the
  walk itself is the workspace's.
- Does the round-trip still hold? Yes: `ItemRef` keeps the spelling, and the
  writer rebuilds it from the `ItemName` and the writing document's path.
  The round-trip test lives with the item tests.
- Does the `@` form on `ItemName` ever leave the crate? No. The joined form
  is how the crate stores a name; `ItemName::as_str` on a document's own
  items still gives the bare name, and nothing new is published.

## Outcome
