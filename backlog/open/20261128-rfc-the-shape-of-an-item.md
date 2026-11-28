# RFC: The shape of an item

## Summary

Settle how a `Document` lets its items be read: how one item is looked up,
and what a caller sees of it once it is. An editor reads a file item by item
-- the pixels of a `sprite`, the elements of a `composition`, where a name is
defined -- so a `Document` is not opaque.

What an item is made of is kept out of
[20261128-rfc-the-public-api-of-the-crate](20261128-rfc-the-public-api-of-the-crate.md)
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

To be settled, one part at a time. The questions the shape has to answer:

- Is an item reached by name, by position, or both?
- Is an item handed out as a type of its own, or as one enumerated type with
  a variant per item type?
- Are an item's members read as fields or through accessors?
- What does an editor see of a reference -- the name as written, or where it
  leads?
- Does an item carry the position in the source it was written at?

## Alternatives

**The JSON element as written.** Rejected in Motivation: it ties every caller
to the written form, and hands out what the crate just checked.

**An opaque document.** Rejected in Summary: an editor cannot read it, and it
is the caller this shape is settled for.

## Open questions

- Does a document handed its items out as one set, or does it keep the
  document a name came from?
- Does an item know its own name, or is the name only the key it is found
  under?

## Outcome
