# RFC: Simplify the format in version 0.2

## Summary

The format has grown more pieces than the language needs. Format version `0.2`
drops six of them: cross-document references (`name@path`), `alias`, the
per-rendering `timescale`, the `rendering` item, the `tint` item, and the
implicit choice of a default picture and palette. `effect` takes over what
`tint` was for, by accepting a `classes` list, and the rule that picks the
default picture and palette is written down instead of left implicit.

This RFC is an overview: it names the six changes and why they are made. Each
one is defined in an RFC of its own, so that the shape of each is settled
where it can be argued about alone. The format stays at `0.1` until those
land.

## Motivation

A document that draws one picture uses more of the format than the picture
needs, and a reader has to hold every item kind in mind to read it. The tint
example in `SPEC.md` is nine items to colour a cat, of which two are shapes,
two are tints, one a composition, one a palette and one a rendering. A
format that is being designed can still be cut down; after `1.0` each of these
would stay forever, since a version is matched exactly and the format never
removes what it has written.

## Design

Version `0.2` removes these from the format. Each is a deletion or a
narrowing, and none adds an item kind.

- **A reference names an item in its own document only.** `name@path`, and
the rules for another document's namespace, its visibility and the table of
what is loaded, go. A reference is a bare name.
- **`alias` goes.** Every item keeps the one name it is defined with, and
there is no second name for it. A document that wants another name for an
item writes the item under that name.
- **Time has one scale.** `timescale` is no longer written: there are
  **1000** units to the second, everywhere.
- **`rendering` goes.** No item says what to draw or in which palettes; a
tool that draws is told the picture and the palettes by its caller.
- **`tint` goes, and an `effect` may give classes.** What `tint` marked -- a
  picture whose sprites a palette colours apart -- an `effect` marks instead,
  by a `classes` list it gives to the sprites of its `item`.
- **The default picture and palette are an explicit rule.** Which picture a
  document draws when none is named, and which palette colours it when none
  is given, are written down as a rule.

## Alternatives

**Keep the format as it is and add to it.** The format is at `0.1` and
nothing outside this repository is committed to it; cutting now costs less
than adding a compatibility story for pieces that turn out unused.

**Remove the pieces in `0.1` without a version change.** The version is
matched exactly and is the marker of a change of shape; a document written
for the old `0.1` would be read wrong rather than refused, so the version is
bumped along with the removals.

**Decide the six in this RFC.** It would be one RFC long enough that no one
reader can hold the reasons for all six, and a disagreement about one would
hold up the rest. The details live in six RFCs and this one only sets out the
shape.

## Open questions

- What happens to a document that still writes a removed member, such as
  `timescale` on a `rendering` or a `name@path` reference? An unknown key is
  already an error, and a removed item kind likewise; each of the six RFCs
  says what its error is.
- Does an `effect`'s `classes` enter a sprite's own `classes`, or sit beside
  them in the palette's matching? Left to the RFC on that change.
- Which item is the default picture? Left to the RFC on the default rule.

## Outcome
