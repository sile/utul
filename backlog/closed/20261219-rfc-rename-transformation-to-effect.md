# RFC: Rename `transformation` to `effect`

## Summary

Rename the `transformation` item to `effect`: its `type` becomes
`"effect"`, and the Rust type `Transformation` becomes `Effect`. The item is
not a way to reshape a picture only: it derives a picture from another by a
list of `ops`, and an op may work on time (a tempo change), on colour, or on
space (a clip). The name `transformation` says "reshape", which is the one
thing the item does not limit itself to.

`Op`, `Clip` and the item's members (`item`, `ops`) keep their names. The
Rust names that carry the old word follow it: `Item::Transformation`
becomes `Item::Effect`, `ItemKind::Transformation` becomes
`ItemKind::Effect`, and `DocumentError` variants about the item keep the
word `effect` where they named the item's kind.

This is the rename that `20261128-rfc-an-op-that-changes-the-tempo` and
`20261128-rfc-add-more-transformations` wait on: both describe ops inside
the item, and both would otherwise have to be rewritten when the name
changes.

## Motivation

The item exists to derive one picture from another:

```json
{"type": "transformation", "name": "tail-clipped",
 "item": "cat-tail",
 "ops": [{"op": "clip", "x": 0, "y": 0, "width": 2, "height": 1}]}
```

Today its ops are all spatial, so "transformation" fits for the moment.
But the ops are already named `ops`, and the two RFCs that add to the list
are a tempo op (stretches a timeline in time) and the flip/rotate/scale ops
(of which the first two are spatial). A tempo op does not transform the
picture's shape: it leaves the pixels alone and changes how long one turn
takes. Called `transformation`, the item would have to say what a time
change has to do with a transformation, and a reader would look for the
tempo op under a name that promises a reshuffle instead of a derivation.

The same list will also be the place for an op that changes colour, if one
is ever asked for. The word that covers space, time and colour alike is
`effect`: an op list that derives the same picture differently.

## Design

- The item `type` is written `"effect"`.
- The Rust type `Transformation` is renamed to `Effect`; `Op` and `Clip` are
  unchanged. `Transformation::name`, `item`, `ops` and their JSON members
  keep their names.
- `Item::Transformation` becomes `Item::Effect`, `ItemKind::Transformation`
  becomes `ItemKind::Effect`, `ItemKind::Transformation`'s display string is
  `"effect"`, and `Item::Transformation`'s doc comments say `effect`.
- `Item::references`, `Document::measure`, `Document::check`, `Item::kind`,
  `Item::name` and `Item::from_json_value`/`fmt_json_members`'s match arms
  follow the new name.
- `DocumentError` variants that name the item's kind as a word (there is none
  today that says `transformation` except through `ItemKind`) keep their
  shape; `ItemKind::Display` says `"effect"`, so an error that names the
  kind through `ItemKind` now says `effect`. `ReferentKind::Picture`'s list
  of picture kinds becomes
  `Sprite | Composition | Effect | Tilemap | Timeline | Tint`.
- `SPEC.md`: every mention of `transformation` becomes `effect` (the noun
  that names the item), the section heading for the item becomes `## effect`,
  and its example `type` becomes `"effect"`. The verb *transformed* in the
  rules (`transformed again`, `transformed, used as a tile`) is the act of
  applying the item's ops, not the item, and is left as it is.
- `README.md`: `transformation` becomes `effect`.
- Backlog items that are open are edited to say `effect`; closed ones are
  the record and are left as they are. A closed item that names
  `transformation` stands as written, and the rename's RFC says so.
- There is no compatibility alias: `"type": "transformation"` is refused by
  the parser as an unknown item type, after the rename.

The rename lands in one change, so no state exists in which the parser reads
`"transformation"` and the evaluator expects `effect` or the other way
round.

## Alternatives

**Keep `transformation` and add the tempo op as `{"op": "tempo"}` inside
it.** Rejected: it works today, but the item's name would then be the one
thing that says "reshape", and the reader has to learn that the item named
`transformation` also changes time. A name that has to be explained away is
the cost the rename avoids, and the rename is cheapest now, before `render`
and the ops exist.

**Name it `mutation`, `modifier` or `filter`.** `mutation` sounds like a
change to the document rather than to a picture; `modifier` and `filter`
suggest a pass over existing pixels, which a `tempo` op is not. `effect` is
the word a picture processor uses for "the same picture, derived
differently", and it covers the non-spatial ops the list already plans.

**Keep the Rust name `Transformation` and rename only the JSON `type`.**
Rejected: the two names would drift, and every error message and doc
comment would have to say which one it means. The rename is one word in a
small enum today; doing it now is cheaper than doing it after the public API
is in use.

**Leave the old JSON type accepted as an alias.** Rejected: the language is
at format version `0.1` and has no compatibility rule yet; accepting two
spellings of the same item type would add a rule to the format that the
rename was meant to simplify.

## Open questions

None. The decision is only the name; no op's meaning changes.

The one thing to check before landing: no item kind currently starts with
or is named `effect`, and `ItemKind::Effect` does not collide with an
existing variant. `ItemKind` today has `Sprite`, `Composition`,
`Transformation`, `Tilemap`, `Timeline`, `Alias`, `Palette`, `Tint`,
`Rendering`, so `Effect` is free.

## Outcome

Done as designed: the JSON type is `"effect"`, the Rust type is `Effect`
(`src/effect.rs`), and `Item::Effect`, `ItemKind::Effect` (whose `Display`
says `"effect"`), `ReferentKind::Picture`, `Item::references`,
`Document::measure` and the `from_json_value`/`fmt_json_members` arms follow
the new name. Tests are renamed the same way (`tests/effect.rs`), as are
the open backlog items that named the item. `SPEC.md`'s heading is
`## effect`, with the noun `transformation` replaced and the verb
*transformed* left as it was; `README.md` says `effect`. Closed backlog items
are left as written. `"type": "transformation"` is now refused as an
unknown item type.

