# RFC: How a name is told apart once it is resolved

## Summary

Settle what makes two written names the same thing once they are resolved:
not the text of the reference, but the item it reached. A reference is
written `red` or `red@shared.json`, and both reach the one item named `red`
in the one document `shared.json`; the language treats them as the same item
wherever it compares them. **Aliases are followed first**: an `alias` is
the same item as what it names, so the identity of an item is the item at
the end of every chain of aliases that names it.

This is not one rule for tints and another for the rest. Every place the
language asks whether two references name the same item -- a palette rule's
`tint`, a rendering's `palettes`, an `item` member, a tilemap cell, a
timeline frame -- compares resolved items, and every such comparison sits
behind the library, which is the one place a reference is resolved.

The name this identity is carried by is the one
[20261214-rfc-a-name-that-carries-the-document-it-is-written-in](../closed/20261214-rfc-a-name-that-carries-the-document-it-is-written-in.md)
settles.

## Motivation

A reference is written either `red` (the same document) or `red@other.json`
(another one). The same item therefore has more than one written form:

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
directories down names it one way, one beside it names it another. Comparing
the strings would make the same tint match in one document and not in
another, and the language has no rule that says which spelling counts.

An alias makes the same point without any path at all:

```json
[
  {"utul": "0.1"},
  {"type": "tint", "name": "red", "item": "cat"},
  {"type": "alias", "name": "crimson", "item": "red"},
  {"type": "palette", "name": "warm",
   "colors": [{"tint": "crimson", "ink": "#cc3333"}]}
]
```

`crimson` is an `alias` of `red`, so naming `crimson` and naming `red` are
naming the same item: the specification already says an alias is
interchangeable with its target. A comparison by written form would tell
them apart, which no reader of the document would guess.

The case is not rare once documents are split: a shared palette and a
shared tint are exactly what a project puts in one file and names from many.
So the question is not whether two spellings collide, but what the language
promises: the paint depends on the item, not on how it was addressed.

The problem reaches every reference, not only tints: a rendering's palette
list, a composition's placement, a tilemap's cell and a timeline's frame all
compare one reference against another. Settling it once, in the library,
keeps every one of them from inventing its own answer.

## Design

An item is identified by **the document the library holds it in and the
name it is written under, after every alias it is reached through is
followed**. Two references name the same item when they resolve to the same
document and the same name; nothing else is compared. An alias names its
target, so an alias is never an item of its own for this purpose: `crimson`
that aliases `red` resolves to `(shared.json, red)`, exactly as `red` does.

To make this possible, the library resolves, and everything else compares
what the library resolved:

- The library is the one place a written reference becomes a resolved
  one: it holds the documents, it knows each one's path, and it is the only
  thing that can turn `red` or `red@shared.json` or `crimson` into an item.
  Nothing outside the library resolves a reference, which is why the
  answer is the same wherever the question is asked.
- A resolved reference is a document path and an item name; in code it
  is the `&Item` that `Library::resolve(&self, reference: &ItemRef) ->
  Option<&Item>` hands back, whose document and `Item::name()` are the
  two parts. The API proposal settles that no type of its own is made
  for it -- a `ResolvedRef` was dropped, since it would only repeat
  `ItemName`'s own API -- and that a caller that compares references
  compares the `ItemName`s of the items `resolve` gives; this RFC
  settles only what is compared.
- The library resolves a written reference by looking it up when it is
  asked, and follows the alias chain then. It keeps no index from a name to
  its target: a picture is a few hundred pixels and a walk to resolve a
  reference is a handful of lookups, so the cache waits until a measurement
  says it is needed -- the same way the plan leaves the rest of the
  optimisation until it is needed. The library is still the one place that
  resolves, and everything else compares what it returns.
- An alias chain is followed to its end, following short chains of `alias`
  items in the same namespace and across documents. A chain that cycles is
  already refused when a document enters the library, so following it here
  always ends.
- Where the language compares one reference against another, it compares
  resolved references: a palette rule's `tint` against the tints a sprite is
  inside, a rendering's `palettes` against what a palette is found by, a
  placement against what a picture is found by, and so on. Each of those
  comparisons is the same comparison.

Nothing is stamped on an item at parse time, and no item holds its own path:
`Document::parse` takes text alone, so a document parses the same wherever it
is written, and what a document is called is a fact of the library, not of
the text. A resolved reference is made by the library, when asked, from a
written one.

## Alternatives

**Compare the written `ItemRef`.** The simplest reading, and the one the
code would have written without asking. Turned down because the same item
has more than one written form: `red` and `red@shared.json` reach the same
tint, and `crimson` reaches it through an alias, so comparing the strings
makes some of them match nothing. The language would then colour a sprite
differently depending on how a rule spells a name, which is not something a
reader of the document can see.

**Compare the name alone.** Turns down the path, so `red` in one document
and `red` in another match the same rules. Turned down because names are
per document: two documents that both define a `tint` named `red` are two
tints, and the language already says a name is scoped to its document. A
match by name would make one palette colour sprites marked by the other
document's tint, which the specification does not say.

**Compare the name and stop at the alias.** Follow the path but not the
`alias`, so `crimson` and `red` are two things. Turned down because the
specification already says an alias is interchangeable with its target and
does not change what the item is; telling an alias from its target would be
the one place the language treated it as a different item, and a reader
would not expect it.

**Normalise the written path into one form and compare that.** Rewrite
`red@shared.json` into a form every spelling of the same target shares, and
compare the result. Turned down because it needs the library's root, and
`Document` does not know its own path; the normal form would have to be
computed by the caller and handed in on every call, which is what resolving
through the library already does, only with an extra spelling to keep in
step. It also does nothing for aliases.

**Give every item an identity at parse time.** Turned down for now: an
identity that is stable across documents has to come from the document's
path, and `Document::parse` takes text alone. It would also make a parsed
document differ from the same text parsed elsewhere, which the round trip
in the plan forbids.

**An index from a name to its resolved target, kept as documents change.**
Turned down for now: it is more to keep right (add, update, remove all have
to keep it in step) and it is not yet needed, since resolving on every
comparison is a handful of lookups. It can be added later without changing
anything this RFC says, since the comparison is the same either way.

## Open questions

- Does the same rule apply to `rendering.palettes` and to every other
  reference? Yes: the specification says a reference is resolved the same way
  wherever it is written, and this RFC only makes every comparison agree with
  that. This is settled, and nothing is left open here.

## Outcome

Implemented as designed: `Library::resolve(&self, reference: &ItemRef) ->
Option<&Item>` in `src/library.rs` looks a reference up through
`Library::get_item` and follows every `alias` to its end, resolving on each
call with no index kept, and gives back `None` for a name that is not in
the library or a chain that loops. `PaletteColor::matches` in
`src/palette.rs` resolves the rule's `tint` through it and compares the
resolved `ItemName` against the tints a sprite is inside, so `red`,
`red@shared.json` and an alias of `red` all match the one item. The tests
that pin it are in `src/palette.rs`
(`a_tint_in_another_document_matches_by_the_item_it_reaches`,
`a_tint_named_through_an_alias_matches_the_same_tint`) and `tests/colors.rs`
(`a_tint_written_in_another_document_matches_the_tint_it_names`,
`a_tint_through_an_alias_matches_the_tint_it_resolves_to`).
