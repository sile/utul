# Plan: Decide how each item kind is laid out in a written document

## Goal

Every item kind has its own decided layout, written down in
[20261128-rfc-how-a-document-is-written](20261128-rfc-how-a-document-is-written.md)
(rewritten as the decisions are made), and `Item::fmt_json_members` in
`src/item.rs` is a thin dispatch over the nine kinds with no layout of its
own; `tests/item.rs` has one test per kind pinning its written form.

The layout is decided one item kind at a time, not at once: each step
decides the kind before it is implemented, and the next step may not rely on
a decision a later step has not made yet.

The existing RFC on the written document is the place the decisions land,
because it is already the proposal about layout; it stays open until the
last kind lands.

## Steps

- [x] The shared shape: the crate has no indent of its own -- the caller's
  `nojson` formatter decides whether and how much to indent -- and the only
  thing the crate does is give a particular item or element a treatment
  other than the standard newline, in one helper.
- [x] `sprite`: `classes` is on one line; `pixels` is left to the
  caller's formatter. Decided, implemented and tested.
- [x] `tilemap`: `tiles` is written a row to a line, each row's cells on
  one line; decided, implemented and tested. Expressing it needed `nojson`
  0.3.17 (the 0.3.16 leak of an element's settings into the array's
  separators); the crate now requires 0.3.17.
- [x] `palette`: decide `colors` (a rule per line or one line each) and a
  rule's `ink`, `blank` and `tint`, write it down, implement and test. A
  rule to a line; decided, implemented and tested.
- [x] `tint`: decide `classes`, write it down, implement and test. It has
  none (classes are a `sprite`'s), so nothing changes and the tint follows
  the shared shape; decided, tested.
- [x] `rendering`: decide `palettes` (references), write it down, implement
  and test. Left to the caller's formatter: a list of references is not
  `classes`, so the array keeps its lines and each palette has its own.
  Decided and tested.
- [x] `composition`: decide `placements` (objects), write it down, implement
  and test. A placement to a line, the array as it is; decided, implemented
  and tested.
- [x] `effect`: decide `ops` (objects), write it down, implement and test.
  Left to the caller's formatter: a `clip` is not a short object and a
  larger op is expected, so neither the array nor an op object is folded
  onto one line. Decided and tested.
- [x] `timeline`: decide `frames` (objects), write it down, implement and
  test. A frame to a line, the array as it is, the same shape as
  `placements`; decided, implemented and tested.
- [x] `alias`: the item is one name and one reference with nothing to
  choose, so it follows the shared shape (like `tint`); decided, tested,
  nothing changed in code.
- [ ] Close the document-layout RFC with an Outcome naming the commits.

## Notes

The RFC was rewritten on 20261221 to a rule ("an array whose elements are
not objects is written on one line") and the change that carried it out was
reverted (`fad0d81`) because the rule lumped `pixels` and `tiles` together
with `classes` and `palettes`, and a picture written as one long line stops
looking like a picture in an editor. That lesson shapes the steps: the rule
is not written first and then applied to every kind. Each kind's layout is
decided against what the kind is for.

Before the steps, an earlier commit (`e95e280`, reverted by `fad0d81`) had
implemented the rule across `sprite`, `tilemap`, `palette` and `rendering`;
its tests in `tests/item.rs` and `tests/rendering.rs` were reverted with it,
so those tests have to be written again per step.

The first step is about the shape every kind shares, and it came out as:
the crate has no indent of its own, and whether to pretty-print is the
caller's, through the `nojson` formatter. What the crate does is limited to
particular items and elements where the standard newline would cost
readability; those get a treatment of their own, and only those. Each later
step names one such place for one kind and says why. If a step needs
`nojson` to do something it cannot, that is where the plan gets stuck; the
fallback named in the RFC (writing the object by hand with
`JsonFormatter::inner_mut`) is a decision for that step, not for this one.

If the plan turns out too big, the steps after `palette` are the ones to cut
first: they are all lists of objects and most likely to follow the same rule.

## Outcome

<!-- NOKORI_TODO: the one section written later, when `nokori close` moves
this file. It stays empty while the plan is open, this comment and all, and
the comment is deleted in the same edit that writes the section -- which is
the close, since `close` refuses a file whose outcome is still empty.

The sections above are written before the item moves: by the time `nokori
close` moves this file, they are written and their comments are gone.

Those sections may be rewritten as long as the item is open, as often as the
understanding changes. What they may not become is a description of work
already done.

Say which steps ran, which did not, and why the ones that did not were left
out. Name the change that carried the plan out, or the item that did, when
the work happened somewhere else.

To refer to another item, link it:
[20261114-bug-empty-input](../closed/20261114-bug-empty-input.md). Link only an item
that is already closed: never link one that is still open, not even as
background. The rule is about this section and not the file: a closed item
may not cite an open one, while an open item may cite either, so a section
above this one may link an open item. Run `nokori explain references` for the
paths and the rule.

An unchecked box in a closed plan means the step was decided against, not
forgotten: `close` does not refuse a plan with steps left, so this section is
where the decision is recorded. A plan that stops partway through and should
be picked up again is not closed -- it stays in `backlog/open/` with the
unchecked boxes showing where it stopped.

Once this section is written, treat the file as closed: do not
edit any part of it again, and append nothing later. If something turns up
later, leave the file as it is and open a new item that cites this one and
acts on it.

Delete this comment in the same edit that writes the section, and commit both
together with the move. -->
