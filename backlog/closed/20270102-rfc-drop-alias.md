# RFC: Drop `alias`

## Summary

The format drops the `alias` item. Every item keeps the one name it is
defined with, and there is no second name for it. This is one of the
changes
[20270102-rfc-simplify-the-format-in-version-0-2](20270102-rfc-simplify-the-format-in-version-0-2.md)
names, and the shape of the rest is that RFC's business.

## Motivation

An `alias` was added to make it easy to switch a sprite, or any other
item, by giving the item a second name a tool would pick up instead. That
kind of switch is something a tool can do on its own -- the tool knows
which item to draw and can name the replacement -- so the format does not
need to carry it.

What an `alias` costs is paid everywhere it is written: every reference
has to say that it may be an alias of the kind it wants, following a chain
that may cycle, and the lookup has two answers for one name (the item as
written, an alias, and the item it stands for). None of that is needed by
any item that stands for nothing but itself.

## Design

`alias` goes.

- A reference names an item by the name it is defined with, and that name
  is the only one it has. `{"type": "alias", ...}` is not an item kind
  any more.
- The rules that spoke of an alias go with it: the chain followed to the
  item at its end, the cycle of aliases, the "original name keeps working;
  the alias adds a second name", the lack of classes on an alias, and the
  line that wherever an item may be referred to by name, an alias of it may
  be used instead. A document that has an `alias` is a document with an
  item of a kind the format does not have, which is an error as it is for
  any unknown kind.
- A document that wants another name for an item writes the item under
  that name: a copy of it, with its own name.
- `alias`'s documentation in `SPEC.md` (the `alias` section) is removed,
  and the mentions of an alias in the other item sections go with it.
- `Alias`, `Item::Alias`, `Item::as_alias`, `ItemKind::Alias` and the alias
  walk in the document (`resolve`, `resolve_item`, `resolve_picture_info`,
  and the check of references) go.

## Alternatives

**Keep `alias` for switching.** The switch is a tool's job: a tool can pick
an item by another name without the format saying so. Rejected because the
cost is in the format -- every reference and every lookup would still have
to follow a chain -- while the benefit is the tool's.

**Keep `alias` for reuse.** The same argument as cross-document
references: copying an item is as good as a second name for it, and often
better, since the copy may be adjusted. Nothing propagates from the copy,
which is what an artist wants anyway.

## Open questions

None.

## Outcome

Done in `78b7cde`.

- `src/alias.rs`, `tests/alias.rs` and the `Alias` export go.
- `Item::Alias`, `ItemKind::Alias`, `Item::as_alias` and the `"alias"`
  case of reading an item go; `{"type": "alias", ...}` is now an unknown
  item type.
- `Document::resolve_item` and `resolve` no longer follow a chain: an item
  is known by the one name it is defined with, so `resolve_item` reads the
  same as `get_item`.
- `Document::find` looks up the reference as it is written; a cycle is
  reported only by `check_cycles`, which no longer speaks of aliases.
- The tests that used an alias as their subject go; the tests that used
  an alias just to carry an `ItemRef` (in `tests/item_ref.rs`) carry it on
  an `effect`'s `item` instead. `tests/item.rs` has a test that `alias` is
  not an item type.
- `SPEC.md` loses the `alias` section and the mentions of an alias in the
  other item sections.
