# Plan: Simplify the format in version 0.2

## Goal

Every change named in
[20270102-rfc-simplify-the-format-in-version-0-2](20270102-rfc-simplify-the-format-in-version-0-2.md)
is decided in an RFC of its own, implemented, and reflected in `SPEC.md`.
The format version in `SPEC.md`, the code and the examples is `0.2`, and the
runner-up question -- what changed between `0.1` and `0.2` -- can be read off
the record of this plan without comparing two versions of the file by hand.

This plan is the list of the work. Each step names the change and the RFC
that decides its shape; the shape is that RFC's business, not this plan's.
This plan holds how the change is tracked and in what order the changes
land, and it may carry the one part of a change that is too small for an RFC.

## Steps

- [x] Write the RFC that removes other-document references (`name@path`):
the rules for another document's namespace, visibility and the table of what
is loaded go, and a reference is a bare name:
[20270102-rfc-drop-references-to-other-documents](../closed/20270102-rfc-drop-references-to-other-documents.md).
- [x] Write the RFC that removes `alias`: every item keeps the one name it
is defined with, and there is no second name for it:
[20270102-rfc-drop-alias](../closed/20270102-rfc-drop-alias.md).
- [ ] Write the RFC that fixes the time scale: `timescale` is no longer
written, and there are 1000 units to the second everywhere.
- [ ] Write the RFC that removes `rendering`: no item says what to draw or
in which palettes, and the caller tells the tool.
- [ ] Write the RFC that removes `tint` and gives an `effect` a `classes`
list; the palette matches those classes in place of the tints.
- [ ] Write the RFC that writes down the rule choosing the default picture
and palette.
- [ ] Write the RFC for
[20261128-rfc-give-an-item-a-note](20261128-rfc-give-an-item-a-note.md),
which is a change to the language as well: it decides `note`, the string a
reader writes on an item.
- [ ] Implement the changes of the seven RFCs on `main`, in the order above;
after each, the crate builds and the tests pass.
(The first one, dropping references to other documents, is implemented in
`f2807ab` and the commits around it, and its plan
[20270102-plan-implement-references-within-one-document](../closed/20270102-plan-implement-references-within-one-document.md)
is closed. The second, dropping `alias`, is implemented in `78b7cde`.)
- [ ] Consider dropping `Document::check`, and checking by the JSON parse
instead: the document's own items are the only thing that is checked once
references to other documents are gone, so the check may be read as part
of the parse. Decide whether it is a change of `0.2` or of a later
version, and write the RFC if it is. (Left out of the steps above on
purpose: it moves less than the removals, and it is not yet decided, so
it is looked at once the rest lands.)
- [ ] Switch the JSON parse and format to the standard nojson way (the
  `TryFrom<RawJsonValue>`/`DisplayJson` impls and whatever nojson takes
  instead of the `from_json_*`/`fmt_json_*` free functions), now that
  dropping the external path left no path argument to pass around: the
  `from_json_value`/`from_json_member`/`fmt_json_value`/`fmt_json_member`
  signatures and the `path` argument they used to take go, and each item
  implements nojson's traits as nojson expects them to.
- [ ] Tidy the public API: with `Library`, `DocumentPath` and the external
  path gone, and with `rendering`, `tint`, `alias` and `timescale` to go,
  go through what `src/lib.rs` exports and what each type makes public,
  and drop or rename what no longer has a reason to be public.
- [ ] Bump the format version: `FORMAT_VERSION` and the header of every
example become `0.2`, and `SPEC.md`'s *Version* says `0.2`.
- [ ] Record what `0.2` holds against `0.1`: the RFCs are the record -- the
seven RFCs above and the overview RFC list what was removed, narrowed and
added, and each names the commit that landed it. A `0.2` section in the
overview RFC answers "what changed in `0.2`" in one place; it is kept up to
date as the steps land and is not owned by this plan.
- [ ] Close the seven RFCs and the overview RFC, and this plan.

## Notes

The steps are finer than the six changes of the overview RFC because each
change needs an RFC of its own: the overview only names them, and writing
the shaping argument is work. That is the seven RFC-writing steps. The one
change that already has an argument written is `note`, so its step is not a
new RFC but the `note` RFC itself, carried through.

The RFC-writing steps are the ones to cut first if the plan turns out too
big: an overview RFC with the changes implemented straight away is still a
`0.2`, even if the per-change arguments are not written. The last step, which
closes the RFCs, presupposes all the steps above it.

What is likely to get stuck: a change that collides with one of the four
RFCs already open in `backlog/open/` -- the extra transformations, the tempo
op, the `note` member and the reading of versions after `1.0`. The tempo op
in particular touches time and `timescale`, and the version step touches
*Version* as well. Read those RFCs before writing the RFC that overlaps them.

One change is a question rather than a settled step: whether `Document::check`
stays a method of its own or the check becomes part of the JSON parse.
After the removals there is one document and nothing outside it to check
against, so the reason the check was separate -- a document checked
against the others -- is gone. Adding it here as context first is the step
above; it is decided after the rest lands, not in this plan.

Where the diff lives: this file is a backlog item and is not published. The
record of what `0.2` holds against `0.1` is the overview RFC and the seven
RFCs it names, and each of the seven closes with an Outcome that names the
commit which carried it. Nothing is moved out of `SPEC.md` on the way to
`0.2`; the removals are deleted from it, so the version history is the
record and not the file.

## Outcome
