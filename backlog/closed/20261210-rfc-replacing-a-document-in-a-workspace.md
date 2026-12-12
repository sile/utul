# RFC: Replacing a document in a workspace

## Summary

Settle how a workspace takes a new document at a path it already holds:
`Workspace::replace` takes the place of the document at a path, and either
the whole workspace still holds with the new one in it, or nothing changes.

Where `add` refuses a path that is already there, `replace` is what an
editor calls when a file it holds is saved: the file changes, and every
document added after it was checked against the old one, so a replacement
checks them again.

## Motivation

An editor is the caller this crate is written for, and its commonest act is
not reading a project: it is saving one file of one. A person types, the
file is written, and the document that was in the workspace at that path is
no longer the document the file says.

What a caller can do today is build the workspace again from nothing. With
three files that is three reads and a parse each, on every save, whether or
not the file that changed is one the others use. The document that changed
is not the only one whose work is thrown away: every document that
references it was checked against the old one, and a workspace built again
checks them all once more -- correctly, but for a save that may have changed
one sprite in one file.

The other way today is a workspace that keeps the old document, which is
worse than slow: everything painted from it is painted from a document the
file no longer says. A workspace that promised each of its documents holds
beside the others would be promising something that stopped being true the
moment a file was saved.

## Design

### The method

`Workspace::replace(&mut self, path: DocumentPath, document: Document) ->
Result<(), DocumentError>` puts `document` at `path` in place of the one that
was there, and either the change is taken whole or nothing changes.

- A path that is not in the workspace is refused: `replace` replaces, and
  adding is what `add` is for. A caller that does not know which of the two
  it has asks `Workspace::get` first, or catches the refusal.
- The document that was at `path` is dropped when the change is taken. The
  caller owns it until then, since `replace` takes the new one by value and
  nothing of the old one comes back (an error hands back no document, for
the reason an error never carries one).

### What a replacement checks

A workspace keeps one promise: every name of every document in it is
defined, every path it names is in it, and no document in it reaches
itself. `replace` keeps the promise exactly as `add` does.

What makes a replacement different from an addition is who may be affected.
A document added at a path was checked before anything named it, so what it
looks at is already in the workspace and nothing in the workspace looks at
it. A document replaced at a path may already be named by others, and every
document that reaches it, directly or through others, was checked against
the old one.

So a replacement looks both ways:

- **The new document itself**, against the workspace with the old one taken
  out: every name it uses, every path it names, and every size and length it
  adds up to.
- **Every document that reaches `path`**, against the workspace with the new
  one in it: every name they use, every cycle, and every size and length they
  add up to. Which documents those are is found by walking the workspace
  from `path` backwards through the paths its documents name, and it is the
  whole of what can have changed.

Nothing else in the workspace is looked at, for the reason `add` does not
look at everything: a document that does not reach `path` sees nothing new,
and the check of the whole is the call for a caller that does not trust it.

### Why it is not a `remove` and an `add`

A `remove` and an `add` would be two moments with a workspace that holds in
neither: between them the path is missing, and every document that names it
is broken in a workspace a caller can look at. A replacement has one moment.

It is also what makes the whole-or-nothing rule cheap. The path is not
emptied and then filled, so a caller that replaces a document with a broken
one finds the old one still there when the call fails, and paints what it
was painting a moment before.

### What a failed replacement leaves

The workspace as it was, with the old document at `path` and every document
that reaches it untouched. That costs what a caller would not want to pay
for nothing -- the checks were done -- but a broken workspace has no use,
and the checks are arithmetic over names and sizes, done again on the next
save if the caller fixes the document and calls again.

## Alternatives

**Building the workspace again**, one document at a time, on every save.
Correct and needs no new method, and it is what a caller does today. The
cost is the whole project re-read and re-parsed on every save, which is the
cost this RFC is about, and it grows with the project rather than with what
changed.

**A replacement that checks only the new document**, touching nothing else.
Rejected: a document that reaches the replaced one was checked against the
old one, so a replaced sprite that changes a picture's size, or a name that
is not there any more, breaks a document the workspace says holds. A
workspace that holds only sometimes is not a workspace.

**A `remove` and an `add`**, two calls a caller makes in order. Rejected: a
workspace between two calls holds in neither, a caller can paint from it
between them, and the whole-or-nothing rule becomes the caller's to keep.

**A replacement at a path the workspace does not hold**, so that `replace`
serves `add` too. Rejected: an editor knows whether it is saving a file it
had or opening one it did not, and a method that does both says less about
what a call means. Keeping the two apart is one `Workspace::get` for the
caller that does not know.

## Open questions

- Does `replace` check every document that reaches the path, or only those
the check would find something wrong in? Every document that reaches it, for
now: which of them a new document can break is not knowable without looking,
and looking is what the check is. A measurement could narrow it later.
- How are the documents that reach a path found? By walking the workspace
backwards from the path through the paths its documents name. No index is
kept for it, for the reason nothing is cached between paintings: a project's
few documents are walked faster than an index is kept right.
- Does a replaced document keep the path it was added under? Yes: the path
keys the workspace, and a replacement is at the same path. A document
traded for another at a different path is a `remove`'s and an `add`'s job,
and this RFC does not add them.
- What if the new document at `path` is the same as the old one? The
replacement is taken, and every document that reaches it is checked again
for nothing. Saying so and doing nothing is an optimisation a measurement
would ask for, and nothing needs it yet.

## Outcome

The replacement landed as `Workspace::update`, not `Workspace::replace`: a
caller standing a document in for another is updating it, and `update` is the
plainer word for it. The name in this RFC's title and body is left as written.

`DocumentError::NotFound { path }` was added for a path the workspace holds
no document at, beside the `DuplicatePath { path }` that `add` gives back.

`update` checks the new document against the workspace with the old one taken
out, then puts the new one in and checks every document that reaches `path`,
found by walking the workspace backwards through the paths its documents
name. A check that fails puts the old document back, and the workspace is as
it was. No index is kept for the walk, as the open questions said: every
document is looked at on every replacement, which is cheap for a project's
few documents.

`add` and `update` share no helper yet. `add` refuses a path already there and
`update` one that is not, and both check a document against the workspace;
the two checks are the same call. A helper for the walk and the re-check is
left for when a second caller needs it, as an alternative to one public
method with a mode said.
