# RFC: Follow an alias from a name

## Summary

Add `Library::resolve_item`, a lookup by `ItemName` that follows every
`alias` to the item at the end of the chain, and give `Item` a set of
`as_*` accessors to ask whether it is a particular kind. Callers stop
following alias chains by hand.

Rename `Library::get_picture_info` to `Library::resolve_picture_info` and
have it follow aliases: every `get_*` lookup keeps reading a name as it
is written, and every lookup that follows an alias starts with `resolve`.

## Motivation

A caller that draws a rendering the user named cannot write the name
without knowing about aliases. `Library::get_rendering(&name)` answers
`None` when `name` is an alias of a rendering, because `get_item` stops at
the alias, and `Library::draw(&rendering, tick)` takes a `&Rendering` that
was fetched by `get_rendering`. So a document that gives `main` a second
name through an `alias` -- which `SPEC.md` says is how a second rendering
is made the one drawn -- makes every caller fail at the lookup, although
every reference *inside* the document already follows aliases.

```json
{"type": "rendering", "name": "alt", "item": "cat"},
{"type": "alias", "name": "main", "item": "alt"}
```

With this document, `get_rendering(&name("main"))` is `None` even though
`main` names the rendering `alt`. The viewer in utu has to reimplement the
alias walk itself to work around it, and how many hops a chain may take and
what a cycle does are utul's to know, not the viewer's.

The walk itself already exists as `Library::resolve(&ItemRef)`: it is
`pub(crate)` and used for every reference inside a document. Only the entry
point is missing: a public lookup by name.

## Design

A lookup on `Library` that takes an `ItemName` rather than an `ItemRef`:

```rust
/// The item `name` names, with every `alias` followed.
///
/// The name says which document to look in, as `get_item` does; the chain
/// is followed to the item at its end. `None` when a name along the way is
/// not in the library, or when the chain comes back to a name it has
/// already followed: `Document::check` refuses such a cycle, so no document
/// that entered the library holds one.
pub fn resolve_item(&self, name: &ItemName) -> Option<&Item>
```

The walk is the one `resolve` already does, so a caller cannot disagree
with the library about what an alias chain means.

`Item` gains accessors that answer whether it is a particular kind:

```rust
impl Item {
    pub fn as_sprite(&self) -> Option<&Sprite>
    pub fn as_composition(&self) -> Option<&Composition>
    pub fn as_effect(&self) -> Option<&Effect>
    pub fn as_tilemap(&self) -> Option<&Tilemap>
    pub fn as_timeline(&self) -> Option<&Timeline>
    pub fn as_alias(&self) -> Option<&Alias>
    pub fn as_palette(&self) -> Option<&Palette>
    pub fn as_tint(&self) -> Option<&Tint>
    pub fn as_rendering(&self) -> Option<&Rendering>
}
```

Every kind has one, matching the variant name, so a caller reads both:

```rust
let rendering = library
    .resolve_item(&name)
    .and_then(|item| item.as_rendering())?;
let frame = library.draw(rendering, tick)?;
```

`Library::get_rendering` is removed: it is the same chain of two steps, and
leaving a second way to get a rendering invites callers to use the one that
stops at an alias. `Library::draw` keeps its signature: it takes a
`&Rendering`, and every reference inside that rendering already follows
aliases through `Document::find`.

`Library::get_item` stays as it is: it is the lookup by the name as written,
and an item that *is* an alias is sometimes what a caller wants (to show
the alias or to edit it).

The line between the two kinds of lookup is the name: `get_*` answers
about the name as it is written, and a lookup that follows an alias says
`resolve` and takes the same walk as `resolve_item`.
`Library::get_picture_info` does not follow aliases today, so it is renamed
to `resolve_picture_info` and made to follow them:

```rust
/// The size of the picture `name` names, with every `alias` followed, and
/// how long one turn of it takes, or `None` when the name names no
/// picture.
pub fn resolve_picture_info(&self, name: &ItemName) -> Option<crate::PictureInfo>
```

The name says which document to look in, as `get_item` does; what it names
is measured after any alias is followed to it. A name with no alias behind
it gives the same answer it gave before, and an alias that ends at a
picture gives the picture's answer instead of `None`.

## Alternatives

**Make `Library::resolve` public.** It is the walk that exists, so it is
the smallest change. Rejected because it takes an `ItemRef`, and a caller
who holds a name first has to wrap it into a reference (`ItemRef::new`) to
ask the library something it already told it when the name was written: a
name is not a reference, and the `ItemRef` type is for references as they
are written in a document. It also asks every caller to decide what to do
with a chain that cycles, when the answer is none at all.

**Fix `Library::get_rendering` to follow aliases.** The caller's problem in
one line. Rejected because it leaves the same trap for every other kind
(`get_picture_info`, a lookup of a palette, of a tint), each of which would
have to remember to follow aliases and get its own fix, and because a
lookup that follows aliases has a different answer from `get_item` with a
name that can mean more than one thing.

**A single `Item::as_picture` instead of one accessor per kind.** Rejected
because "picture" is a set of kinds (`sprite`, `composition`, `effect`,
`tilemap`, `timeline`, `tint`) and a caller with a sprite in hand still
would not get its rows; a loop with a match on `Item` over all nine kinds
would have to be written by every caller anyway. The per-kind accessors are
what the `Item` enum already exposes as `kind()` and `name()` for the
common questions.

## Open questions

None.

## Outcome

Accepted as written, with `get_picture_info` renamed to
`resolve_picture_info` and made to follow aliases: every `get_*` lookup
reads a name as it is written, and every lookup that follows an alias
starts with `resolve`.

Landed in `d8d48d6`: `Library::resolve_item` and the nine
`Item::as_*` accessors are public, `Library::resolve` delegates to
`resolve_item`, `Library::get_rendering` is removed, and
`resolve_picture_info` replaces `get_picture_info`.
