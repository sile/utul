# RFC: How versions after 1.0 are read

## Summary

Decide what happens when a document says a version other than the one the
implementation reads. Today only an exact match is read; this RFC settles
whether a later reader may read an older document, and an older reader a newer
one.

## Motivation

Exact matching works while the format is at `0.1`, where every change is meant
to be breaking and there is nothing to be compatible with yet. Once a version
is published it stops being enough: a document written at `1.2` that uses no
feature of `1.3` is unreadable by a `1.3` implementation for no reason a user
can see, and every document would have to be rewritten at every release.

## Design

Sketch only; what is written at each line is the decision this RFC asks for.

The shape is the usual one for `major.minor`:

- A **minor** bump adds and does not change: everything valid in `1.2` is
  valid in `1.3` and means the same. A reader of `1.3` reads `1.2` documents;
  one of `1.2` refuses a `1.3` document, since it may use something new.
- A **major** bump may change meanings. Nothing crosses a major boundary.

What that leaves to settle is what a reader of `1.2` does with a `1.4`
document that may use a feature added in `1.4` -- refuse, or read it and fail
only where the new thing is actually used.

## Alternatives

Exact matching for ever. Simple and predictable, but it makes a release
break every document in the world, so it is only tenable while the format is
unreleased.

Reading any version and failing where something is not understood. More
convenient, but it makes "the file was read" a thing that can be true and
false for the same file depending on what is inside it, and there is no way
to tell a reader that its result is a guess.

## Open questions

- Does a `1.2` reader read a `1.4` document that uses nothing newer? The
  sketch says no, so that the answer does not depend on reading the file
  first.
- Is the minor number the only signal, or does a document also declare what
  it uses?
- When does `0.x` stop being exact-match: at `1.0`, or at the first `0.x`
  that anything outside this repository reads?

## Outcome
