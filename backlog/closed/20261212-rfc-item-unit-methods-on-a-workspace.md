# RFC: Methods for one item at a time on a workspace

## Summary

A workspace gains `add_item`, `update_item` and `remove_item`, each taking the
path of a document it holds and acting on one item of that document. Every one
of them runs the checks a replacement of the whole document runs, so a
workspace that held with the document in it holds with it after the call.

## Motivation

An editor changes one sprite in one file and calls `Workspace::update` with
the whole document built again. What it changed is one item, and what the
workspace checks is every document that reaches the file. The call says
nothing about the item: a caller that wants to add a sprite to a document it
holds either builds a new document or takes the document out, changes it and
puts it back, and there is no call that says "this item, in this document".

This RFC speaks about that and does not change it. Every document in a
workspace is held behind `Workspace::get`, which hands out `&Document` and
nothing else. The rule kept is that a caller never holds a `&mut Document` a
workspace also holds: a document is changed by handing a new one in, and the
workspace decides whether it is taken. Ways of changing one item from outside
that keep the rule are what this RFC settles.

## Design

Three methods on `Workspace`, each taking the path of a document the workspace
holds and nothing else:

```rust
pub fn add_item(&mut self, path: &DocumentPath, item: Item) -> Result<(), DocumentError>;
pub fn update_item(&mut self, path: &DocumentPath, item: Item) -> Result<(), DocumentError>;
pub fn remove_item(&mut self, path: &DocumentPath, name: &ItemName) -> Result<(), DocumentError>;
```

A path the workspace holds no document at is refused with
`DocumentError::NotFound`, as `update` refuses it.

### What each one does

- **`add_item`** puts `item` in the document at `path`. A name the document
already has is refused with `DocumentError::DuplicateName`, since one
document has one item per name.
- **`update_item`** takes the place of the item of the document at `path` that
  has the same name as `item`. A document with no item of that name is
  refused with a refusal of its own, an `ItemNotFound { item }` beside the
  `NotFound { path }` of a missing document, since `update_item` updates and
  adding is what `add_item` is for.
- **`remove_item`** takes the item named `name` out of the document at `path`.
  An item that another item of the document, or of any document that reaches
  it, names is **refused**: removing it would leave a name undefined in a
  workspace that held a moment before. A document with no item of that name
  is refused the same way `update_item` refuses one.

### What every one of them checks

`add_item`, `update_item` and `remove_item` check what `update` checks, in the
same order:

- the new document against the workspace with the old document at `path`
  taken out;
- then every document that reaches `path`, against the workspace with the new
  document in it.

Sizes and lengths are part of that check, as they are for `update`: an item
that changes the size of a picture another document places is refused.
Everything is decided before the workspace changes, so a refused call leaves
the workspace as it was and the document at `path` as it was.

## Alternatives

**`&mut Document` from the workspace**, so that a caller changes an item in
place and calls a `commit` of some kind. Rejected: the workspace's promise is
that every document in it holds, and a document a caller can write to breaks
that promise between the borrowing and the commit. The rule kept is that
`get` hands out `&Document` and nothing else.

**Only `update` with the whole document**, the state now. Rejected only for
what the caller has to say: the call describes a document it built from a
document it had, and an editor changing one item says nothing about it.

**One method with a mode**, `change(path, Change::Add(item))` and so on.
Rejected: an editor's act is one of the three, and a mode is a thing the
caller has to name and match on before the call reads as what it does.

## Open questions

- May `add_item` take the place of an item that is already there? No: adding
  and updating are the acts an editor does, and a caller that does not know
  which it is asking works out the item by name first, as it does for `add`
  and `update`.
- May `update_item` rename an item? No: the name is what `update_item` finds
  the item by, and a renamed item is one removed and another added, which is
  refused while anything still names the first.
- How is a path handed to these methods, by `&DocumentPath` or by value? Not
  settled here. `update` takes it by value, since it is a replacement of the
  whole; these three look something up and do not keep it, and a call that
  takes `&DocumentPath` does not make the caller clone it for each item it
  changes. Which one is settled when the first of them is written.
- Is there a form that takes changes of several items in one call? Each of
  the three act on one item at a time, so a change that has to be made as
  several acts cannot be made in one call. A rename is the case: an item
  under a new name is a `remove_item` and an `add_item`, and the first is
  refused while anything still names the old one, so a renaming together
  with the items that name it is refused at the first of the calls even
  though the end state holds. A call taking a list of changes would apply
  them together and check once, so that the states in between are never
  states of the workspace. Left out for now: an editor's usual act is one
  item changed in one file, and a list has a shape of its own to settle --
  whether a mixed add, update and remove is one list, and what a list that
  is refused leaves (nothing, by the same rule as a replacement). The cost
  of the many checks is not the reason to doubt it: what a check walks is
  names and sizes, and a walk made fast inside is the crate's own business.
  One at a time until a caller needs several kinds of change together.
- Do the three share a helper with `add` and `update`? `update` and these
  three have the same walk, the same re-check and the same put-back. When
  the first of them lands, `add` and `update` are written to use what the
  three use, so that one call reads as one thing in one place.

## Outcome

Accepted as written: `Workspace::add_item`, `Workspace::update_item` and
`Workspace::remove_item`, each taking `&DocumentPath` and one item or name.
`update` keeps taking its path by value, since it stands a whole document in
for another; the three that look a document up and change one item of it take
the path by reference so that a caller changing several items does not clone
it once for each. The two forms differ for the reason the calls differ.

`DocumentError::ItemNotFound { name }` was added for a document with no item
under the name asked for, and `DocumentError::ItemReferenced { name, item,
reference }` for taking out an item another item names.

`remove_item` refuses an item that anything names, in the document or in a
document that reaches it, found by walking backwards from the document's
path. Every one of the three builds the document with the change, hands it to
the same put-in-place-and-check call `update` uses, and leaves the workspace
as it was when the check refuses.

Nothing is optimised yet. Each of the three clones the document, changes one
item and checks the document and everything that reaches it, and `update`
checks the same way for a whole document. Making that cheaper is left for
later: what is checked is names and sizes, the workspace's documents are few,
and a fast path kept wrong is worse than a check run again.
