# RFC: A path a reference is read against

## Summary

Settle what the path in `name@path` is relative to: the document that
writes it, as the specification says, and not the root of the workspace.
To do that, resolving a reference must know where the document that writes
it sits, so `Document::check` takes the document's own path beside the
workspace, and every reference is joined to that path before the workspace
is asked for it.

The specification does not change: this is the rule it already writes, made
something the code can do.

## Motivation

The specification says, of `name@path`:

> The path is relative to the document that writes the reference.

A document two directories down therefore names a document beside it by a
name that a document at the root names differently:

```text
d/foo.json         names e/baz.json as `e/baz.json`
d/e/bar.json       names d/e/baz.json as `baz.json`
d/e/baz.json
```

Those three files are right there, and the references between them are
exactly what the specification says they are. But a workspace holds a
document under the path it was handed in, so it holds the third as
`d/e/baz.json`. Nothing joins `baz.json`, as written in `d/e/bar.json`, to
that key. The code asks the workspace for `baz.json`, which is the root of
the workspace, finds nothing there, and reports `d/e/baz.json` as a
reference to a document no document has -- while the file sits beside the
one that names it.

There are three results, and all three are wrong in the same direction:

- A project cannot put its documents in directories at all, unless every
  reference is written as the path from the root and every document is
  added at the root too. The specification allows directories, and nothing
  in it says the root is where paths begin.
- The error is about a document nobody wrote: `baz.json` is reported as
  missing when the document named is `d/e/baz.json`.
- A reference means what it means depending on where its document was
  *added*, not where it is written: the same text added at `d/e/bar.json`
  and at `bar.json` names two different `baz.json`s, and nothing in the
  document says which. The rule the specification gives is about where the
  document is, so the path the caller chose when it added the document has
  quietly become part of the language.

## Design

A reference is read against the path of the document that writes it.
Joining them gives the path the workspace is asked for:

- the directory of the writing document, then the path as written. A path
  with no `/` at all is a document beside the writing one.

So `d/e/bar.json` naming `baz.json` asks the workspace for `d/e/baz.json`,
and `d/foo.json` naming `e/bar.json` asks it for `d/e/bar.json`.

The path of the writing document therefore has to be in hand wherever a
reference is resolved, and a `Document` does not know its own path, which
`20261128-rfc-the-public-api-of-the-crate` settles. Instead the caller hands it in:

```rust
impl Document {
    pub fn check(
        &self,
        path: &DocumentPath,
        workspace: &Workspace,
    ) -> Result<(), DocumentError>;
}
```

This `path` is the smallest fix and is what the workspace carries today's rule
with; a later RFC
(`20261214-rfc-a-name-that-carries-the-document-it-is-written-in`)
removes the argument again, by joining the path into each item's name at
parse. Both carry the same rule; this one carries it as written, the other
carries it as the shape of the value.

`path` is where the document is, or is about to be, held in the workspace.
`check` is what the workspace calls as it takes a document in, so the path
it hands in is the one the document is held under.
Every reference inside -- an `item`, a placement, a tile, a frame, a
rendering's palette, a palette's tint -- is joined to it before the
workspace is asked, and so is every path listed by `external_paths`, which
now lists the joined paths rather than the written ones.

The workspace joins and asks with one rule, so a document added at
`d/e/bar.json` and the same text added at `bar.json` name different
`baz.json`s. That is the rule the specification gives: the meaning of a
reference comes from where the writing document sits, and an editor that
has a document in a directory has a path for it.

What is left to the caller is only the path of the document in hand: the
paths it writes are joined to that path, exactly as the specification says,
and the workspace is never asked about a path as written.

Under this rule a reference in `d/e/bar.json` cannot name `d/foo.json`: a
path may not use `.` or `..`, so there is no way to step out of a directory.
That is on purpose. Allowing `..` would let a parent and a child name each
other, which makes a document cycle easy to write, and it would make the
order documents have to be read in harder to see. A pixel-art format that
keeps its documents in directories does not need to climb out of them, so
the limit stays.

## Alternatives

**Read the path against the root of the workspace.** This is what the code
does today: the workspace holds documents under the path they were handed
in at, and asks for a written path as it is. Turned down because the
specification says the path is relative to the writing document, and this
reading makes `baz.json` mean the root's `baz.json` rather than the one
beside `d/e/bar.json` -- so a project with directories cannot name a
document beside it, which is the ordinary case.

**Have the document hold its own path**, set at parse time, so that a
reference can be joined without an argument. Turned down for the reason the
public API RFC turns it down: the same text is written at one path and
edited before it is saved at another, so a document that holds its path
cannot be the one value an editor hands around while a person types.

**Have the workspace remember which document it is resolving**, set before
`check` walks and read by the walk. Turned down because it is an argument
in disguise: it adds state to the workspace that must be set and cleared
around every walk, and a workspace that holds a document mid-walk answers
questions about paths differently than one that does not.

**Forbid directories**, so that every path is a file name and the question
does not arise. Turned down because the specification allows a path with
`/` in it and the crate already reads one, and a project that grows beyond a
handful of documents wants them in directories.

## Open questions

- Must a reference be able to reach a document in a parent directory? No.
  `.` and `..` stay refused on purpose: they make a document cycle easy to
  write and make the reading order harder to see, which is what the format
  wants to avoid. A file format is not a programming language and does not
  owe anyone a way to climb a directory tree. If a project ever needs it,
  it is a question of the format for its own RFC.
- Does a `Document` needs to know where it sits for anything other than
  joining? No: the path is used to join, and to join only. A document that
  is never checked against a workspace -- the one an editor is typing --
  still parses, because parsing takes text alone and never looks at a
  reference's path.

## Outcome

Met by the work of the plan
`20261214-plan-a-name-that-carries-the-document-it-is-written-in`, which
went further than this RFC's own design: a document now holds its
own path, `ItemName` carries the path of the document it is written in,
and every reference is joined to that path at parse, so `check` takes no
path argument at all. The rule is the one this RFC set out -- a reference
is read against the path of the document that writes it -- and `.` and
`..` stay refused.
