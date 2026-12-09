# RFC: The shape of an item

## Summary

Settle how a `Document` lets its items be read: how one item is looked up,
and what a caller sees of it once it is. An editor reads a file item by item
-- the pixels of a `sprite`, the elements of a `composition`, where a name is
defined -- so a `Document` is not opaque.

What an item is made of is kept out of
`20261128-rfc-the-public-api-of-the-crate`
on purpose: that RFC settles which parts there are, this one settles the
shape of the one part a caller reads directly.

## Motivation

A `Document` that only answers "is this file valid" is enough for a tool that
writes a file and looks at it. It is not enough for an editor, the other
caller the crate has, and the one whose needs are hard to add later:
highlighting a line, showing one sprite in a panel, and completing a name all
read the items of a file that is not drawing anything yet.

An item handed out as it was written -- the JSON element, as a tree -- would
let an editor read anything, but it would tie every caller to the written
form: a field renamed in the language becomes a change to every editor that
walks the tree, and the crate would hand out the very thing it just checked.

## Design

Settled so far: **one enum, and a type of its own per item type**. An item is
handed out as `utul::Item`, an enum with one variant per item type, and each
variant carries that type's own struct:

```rust
pub enum Item {
    Sprite(Sprite),
    Composition(Composition),
    Transformation(Transformation),
    Tilemap(Tilemap),
    Timeline(Timeline),
    Alias(Alias),
    Palette(Palette),
    Tint(Tint),
    Rendering(Rendering),
}
```

- The enum is not marked `#[non_exhaustive]`: a caller that handles every
  kind of item should get a compile error when a kind is added, so the new
  kind is handled rather than falling through a wildcard arm.
- The structs live at the crate root next to `Item`, re-exported like
  `Frame` and `Rgba` are, so a caller writes `utul::Sprite`, not
  `utul::item::Sprite`.
- What each struct holds is settled here too, one struct at a time; the
  questions still open are listed below.

A reference is `utul::ItemRef`, an enum of two: `Local(ItemName)` for a name
in the same document, and `Remote { name: ItemName, path: DocumentPath }` for
one in another. The path is an `utul::DocumentPath`, not a `String`: it is
never empty, never starts with `/`, and none of its parts is `.` or `..`,
so that no path walks out of the directory it is written in. Only `new` and
`TryFrom` make one, so a caller building an item by hand cannot make a path
that breaks the rule either. A `String` would let the path in -- and the
language would have to check it again, where it would rather be sure.

Two things learned from writing `Sprite`: a member with no order to it is
held in a type that has no order, and a member with a rule to it keeps the
rule in the type.

A sprite's `classes` carry no meaning in any order -- a palette asks
whether a sprite has a class, not where the class is listed -- so they are
held in a `BTreeSet<ClassName>`, not a `Vec`. A `Vec` would let a caller
build a `Sprite` by hand with a class twice, which the language says is the
same as once; the set cannot.

A sprite's rows must be the same length, and a name must not contain `@`.
Both are held in private fields, made only by a `new` that returns `None`
or through `TryFrom`, so that nothing -- neither the parser nor a caller
building an item by hand -- can make one that breaks the rule.

A member that is optional and empty is left out when the item is written
back: a sprite with no `classes` is written without the member, so that a
document read and written is the same text.

A member is read the way it is held. A member with no rule to it and no
order to it -- a sprite's `name`, a composition's `width` -- is a `pub`
field, so a caller builds the item it means without a call for each member.
A member with a rule or with an order that does not belong in the written
form keeps it in a private field behind a `new` or a `TryFrom`, which is
what `SpritePixels` and `TilemapTiles` are: the accessor is the rule, and a
field would let it be broken.

An item knows its own name. The name is a member every item holds, not only
the key it is found under, so a caller holding an item can say what it is
without keeping the key beside it.

The version header is not an item. It is the first element of a document and
nothing else: it belongs to no namespace and holds nothing but the version,
so it gets no type of its own and no variant of `Item`. What a header is
read as is settled where a document is read.

An item does not carry the position in the source it was written at. The
crate is not a text editor that keeps a position before and after an edit:
a document is read whole or not at all, and a caller that draws or builds
from items has no use for where one was written. A failure is reported where
it happened -- the document, and the item as it was read -- so a position in
an item would answer a question no caller of this shape asks.

## Alternatives

**A type of its own per item, with no enum over them.** Rejected: the caller
that wants to know what kind an item is -- an editor colouring a list, or a
painter switching on it -- would need a trait object or a chain of downcasts,
and a new kind would not break a caller that ignores it.

**The JSON element as written.** Rejected in Motivation: it ties every caller
to the written form, and hands out what the crate just checked.

**An opaque document.** Rejected in Summary: an editor cannot read it, and it
is the caller this shape is settled for.

## Open questions

- How a `Document` hands its items out -- by name, by position, as one set,
  and whether an item keeps the document a name came from -- is
  `20261128-rfc-the-public-api-of-the-crate`'s
  question, not this RFC's: a document hands its items out in the order they
  are written, and an item that names another document says so in its own
  reference, so no item needs to keep the document a name came from.

## Outcome

One enum, and a type of its own per item type. `utul::Item` is an enum with
one variant per item type, not `#[non_exhaustive]`, and each variant holds
that type's struct, re-exported at the crate root: `utul::Sprite`,
`utul::Composition`, `utul::Rendering` and the rest. A caller writes
`utul::Item::Sprite(sprite)` and matches on the kind it cares about, and a
new kind is a compile error until it is handled.

A reference is `utul::ItemRef`, either `Local(ItemName)` or
`Remote { name: ItemName, path: DocumentPath }`, so a name that is not this
document's cannot be written without a path, and a path cannot walk out of
the directory it is written in.

A member that has a rule or a hidden order keeps it in a private field
behind a `new` or a `TryFrom`; a member with neither is a `pub` field. A
sprite's `classes` are a `BTreeSet<ClassName>`, a sprite's rows and a
tilemap's rows are private, and a name without `@` is made only by `new`.
An optional member that is empty is left out when the item is written back,
so a document read and written is the same text.

An item knows its own name. The version header is not an item and gets no
type of its own. An item does not carry the position in the source it was
written at: the crate is not a text editor that keeps positions across an
edit, and an error is reported where it happened.
