# Plan: Decide how each item kind is laid out in a written document

## Goal

Every item kind has its own decided layout, written down in
[20261128-rfc-how-a-document-is-written](../closed/20261128-rfc-how-a-document-is-written.md)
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
- [x] Close the document-layout RFC with an Outcome naming the commits.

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

All nine steps ran and the plan is done. Every item kind's layout is in
[20261128-rfc-how-a-document-is-written](../closed/20261128-rfc-how-a-document-is-written.md),
and each has a test pinning its written form: `tests/sprite.rs`,
`tests/tilemap.rs`, `tests/palette.rs`, `tests/tint.rs`, `tests/rendering.rs`,
`tests/composition.rs`, `tests/effect.rs`, `tests/timeline.rs` and
`tests/alias.rs`. `Item::fmt_json_members` dispatches to the kinds with no
layout of its own; the only kinds whose code changed are `sprite`
(`classes`), `tilemap` (`tiles`), `palette` (`colors`), `composition`
(`placements`) and `timeline` (`frames`), each with
`nojson::json(|f| { f.set_indent_size(0); ... })` at the element; the rest
follow the caller's formatter.

The steps were decided and implemented one at a time, as planned, in the
commits named in the RFC's Outcome.
