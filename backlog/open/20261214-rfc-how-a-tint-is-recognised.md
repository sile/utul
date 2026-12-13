# RFC: How a tint is recognised

## Summary

Settle how a palette rule tells whether a sprite is inside its `tint`: not by
the reference as written, but by what the workspace resolved it to. A tint
is recognised by the item it names, wherever it is written from, so one
`tint` item written in one document is the same tint to every palette that
names it, whether as `red` or as `red@shared.json`.

## Motivation

A palette rule names its tint with an `ItemRef`, which is written either
`red` (the same document) or `red@other.json` (another one). The same item
therefore has more than one written form:

```json
[
  {"utul": "0.1"},
  {"type": "tint", "name": "red", "item": "cat"},
  {"type": "palette", "name": "warm",
   "colors": [{"tint": "red", "ink": "#cc3333"}]}
]
```

```json
[
  {"utul": "0.1"},
  {"type": "palette", "name": "warm",
   "colors": [{"tint": "red@shared.json", "ink": "#cc3333"}]}
]
```

Both name the same `tint` item, and the language says a palette colours a
sprite by the tint it is inside. If matching compared the written form, the
second palette would colour nothing, and adding `@shared.json` to a rule
would change its meaning without the language saying so. Worse, the same
item is written differently from different documents: a document two
directories down names it `shared.json`, one in the same directory names it
`shared.json` as well, and one beside it names it another way. Comparing
the strings would make the same tint match in one document and not in
another, and the language has no rule that says which spelling counts.

The case is not rare once documents are split: a shared palette and a
shared tint are exactly what a project puts in one file and names from
many. So the question is not whether two spellings collide, but what the
language promises: the paint depends on the item, not on how it was
addressed.

## Design

A tint is recognised by the pair (the document it is written in, the name
it is written under), and the document is the one the workspace resolved the
reference to, not the text of the reference. Two references name the same
tint when they resolve to the same document and the same name; nothing else
is compared.

To make this possible, drawing answers the tint against resolved values
rather than written ones:

- A `tint` item carries its own identity: the name it is defined under and
the document the workspace holds it in.
- When a rule's `tint` is looked up, the lookup goes through the workspace,
  so `red` in the drawing document and `red@shared.json` from another are
  the same tint when both reach the `tint` item named `red` of the one
  document `shared.json`.
- A sprite is inside a set of tints, and a rule matches it when the rule's
  resolved tint is in that set. The set is what the walk up from the sprite
  collected: every `tint` between the rendering's `item` and the sprite,
as the composition, tilemap and timeline place it.

The type of the set follows: it holds resolved tints, not written `ItemRef`s.
`PaletteColor::matches` cannot be asked with an `ItemRef` alone, because an
`ItemRef` says how the tint was written and not what it is. The match is
`PaletteColor::matches(&self, sprite: &Sprite, tints: &[TintRef]) -> bool`
where `TintRef` is the resolved pair, or the equivalent the API proposal
chooses -- the exact name is settled there, and this RFC settles only what is
compared.

## Alternatives

**Compare the written `ItemRef`.** The simplest reading, and the one the
code would have written without asking. Turned down because the same item
has more than one written form: `red` and `red@shared.json` reach the same
`tint`, and comparing the strings makes one of them match nothing. The
language would then colour a sprite differently depending on how a rule
spells a name, which is not something a reader of the document can see.

**Compare the name alone.** Turns down the path, so `red` in one document
and `red` in another match the same rules. Turned down because names are
per document: two documents that both define a `tint` named `red` are two
tints, and the language already says a name is scoped to its document. A
match by name would make one palette colour sprites marked by the other
document's tint, which the specification does not say.

**Normalise the written path into one form and compare that.** Rewrite
`red@shared.json` into a form every spelling of the same target shares, and
compare the result. Turned down because it needs the workspace's root, and
`Document` does not know its own path; the normal form would have to be
computed by the caller and handed in on every call, which is what resolving
through the workspace already does, only with an extra spelling to keep in
step.

**Give every item an identity at parse time.** Turned down for now: an
identity that is stable across documents has to come from the document's
path, and `Document::parse` takes text alone. It would also make a parsed
document differ from the same text parsed elsewhere, which the round trip
in the plan forbids.

## Open questions

- Does the resolved tint live in the `Tint` item, or does the drawing walk
  carry the pair `(path, name)` on its own? The `Tint` item is parsed without
  knowing its document, so the path has to come from the workspace when the
  item is handed over; either it is stamped on the item when it enters, or
  the walk keeps it beside the item. Which one is decided when `Draw` and
  `Workspace` are written, and either answers this RFC.
- Does the same rule apply to `rendering.palettes` and to every other
  reference? Yes: the specification says a reference is resolved the same way
  wherever it is written, and this RFC only makes the tint match agree with
  that. The RFC does not change any other reference.

## Outcome
