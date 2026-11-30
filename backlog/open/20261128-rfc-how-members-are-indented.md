# RFC: How members are indented

## Summary

Settle how a member of an item is laid out when the item is written back as
JSON: whether some members go on one line while the rest of the object is
spread over several, and who decides it.

## Motivation

A document is read and written back, and the text it is written as is read
by people as much as by the crate. A sprite's `pixels` are rows, and a row
per line is what makes them read as a picture; a sprite's `classes` are a
few short names, and spreading them over a line each makes a sprite long for
no gain. The same holds for other items: some members are shape (rows,
elements, frames), and some are a handful of words.

`nojson` can mix layouts within one value -- `JsonFormatter::set_indent_size`
and `nojson::json(...)` let one member be written with a different indent
from its neighbours -- so the question is not whether it can be done, but
whether the language says it is done, and by whom.

One limit that shapes the answer: inside `JsonFormatter::object`, the
`JsonObjectFormatter` handed to the callback has neither `set_indent_size`
nor `get_indent_size`, and `member` emits the comma and the newline before
the next member. So a member written at a different indent has to be written
as a value of its own (`f.member("classes", &nojson::json(|f| ...))`), and the
member after it is still written by the enclosing object. A member that ends
up last in the object leaves the closing brace with no newline before it. A
member that is written short therefore has to be kept away from the end of
the object.

## Design

To be settled. The questions:

- Does the language say how an item is laid out at all, or is every item
  written the way the caller's `JsonFormatter` is set up, member by member?
- If the language says it, which members are written short? `classes` of a
  sprite is the case that raised the question; the elements of
  `composition.items`, the rows of a `tilemap`, and the colours of a
  `palette` are the members it has to be answered for next.
- Is the indent of a short member a number the item carries, a fixed one the
  crate picks, or none at all?
- Does the member order change so that a short member is never last, or does
  the closing brace get its newline some other way?
- Does spacing follow the indent -- `["body", "tail"]` with spaces, or
  `["body","tail"]` without? A short member that keeps the enclosing
  spacing reads as a list of names, which is what it is.

## Alternatives

**Leaving it to the caller.** A caller that wants a short member sets the
indent itself and never calls the crate's `DisplayJson` for that member.
Rejected as the whole answer: the caller would be writing the item's JSON by
hand, which is the form the crate is supposed to own.

**A layout type per item** (`SpriteText { pixels: usize, classes: usize }`
or the like). Rejected as too much: it puts a member's layout in the data,
where it has to be defaulted, kept when an item is cloned, and written by
whoever builds the item -- and the members are fixed, so the type adds
nothing a constant does not.

**Writing the object by hand with `JsonFormatter::inner_mut`.** The layout
can be exact -- the indent is the formatter's own, and any member can be
short -- at the price of writing the commas, the newlines and the closing
brace by hand, in a second place that has to agree with `nojson`'s own
rules. Not chosen while the member that needs it is one.

## Open questions

- Does the crate's writer aim at one canonical layout, so that a written
document is byte for byte what a re-read and re-written one is? The
round trip tests compare text today, and a layout chosen per member would
make that comparison depend on the layout.
- Should `nojson` itself grow a way to write one member at another indent
-- the formatter for an object has no `set_indent_size` -- so that a member
can sit anywhere in the object? The crate can live with the limit until
then.

## Outcome
