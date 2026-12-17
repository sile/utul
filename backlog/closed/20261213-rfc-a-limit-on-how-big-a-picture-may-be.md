# RFC: A limit on how big a picture may be

## Summary

Settle that a picture has a largest size, that no picture may be wider or
taller than it, and that a document asking for a bigger one is an error when
it is parsed. The language says the number; every size in it is compared
against that number while a document is read, so a document that asks for a
picture too big to draw is refused before anything is drawn.

## Motivation

Every picture's size is worked out from what the document says, and a
`composition` says its size outright:

```json
{ "type": "composition", "name": "huge", "width": 100000, "height": 100000, "placements": [] }
```

That document is valid JSON, every member is one the item defines, and no
number in it is negative. Nothing in the language says it is wrong, and
drawing it would ask for four hundred billion pixels, which no machine can
hand over. The same holds for a `tilemap` of many cells, whose size is the
cells times the cell size, and for a `transformation` whose `clip` says the
result's size. Today the rule is that the crate does no guessing and no
panicking; a picture too big for any machine is a case neither rule covers,
because the failure would come from the machine rather than from the
language.

A pixel art language has no use for a picture of a hundred thousand cells
across: a sprite is drawn a cell at a time by a person, and a screen shows
thousands of pixels, not billions. The limit costs nothing a caller wants,
and it turns a case that today fails somewhere inside an allocation into one
that fails with a `DocumentError` that says where.

## Design

The language gives one number, the most cells a picture may have across or
down: `1024`. Any picture wider than `1024` or taller than `1024` is an
error, whichever item computes that size:

- a `composition` whose `width` or `height` is bigger;
- a `tilemap` whose cells times its cell size is bigger;
- a `transformation` whose `clip` makes a bigger result;
- a `sprite` with more than `1024` cells in a row or more than `1024` rows,
  though a sprite that big is written by hand one cell at a time.

The check is made where the size is worked out, so it covers the shapes a
document computes as well as the numbers it writes down, and it is part of
what a document is checked for -- the check a document goes through when it
is parsed, and again when a workspace takes it against the documents it
names. A `timeline` and a `tint` take their size from the picture they hold,
so a picture that passes passes through them too.

What is limited is each of the two sides, not the number of pixels. A picture
`1024` by `1024` is allowed and takes a million pixels, which is a quarter of
a typical screen's memory for one picture; a picture of `1024` by one is
allowed as well, and a picture of `2048` by one is not, though it has fewer
pixels than the square. The rule is easy to state and easy to check, which is
worth more than the few bytes that a rule about the area would save.

## Alternatives

**A limit on the number of pixels rather than on each side.** A square of
`1024` by `1024` and a strip of `65536` by `16` have the same pixels, and a
rule about pixels would allow both. Turned down: the two comparisons are
simpler to state and to check than one comparison and a multiplication, and a
number of pixels says nothing about a row, which is where a picture drawn a
row at a time is awkward.

**A limit of `65535`, the most a `u16` holds.** Turned down as far more than
a pixel art picture needs: a picture of a hundred thousand cells across is
not something a person draws, and `1024` is already beyond what a screen
shows. Keeping the number small keeps it one a reader can hold in mind.

**A limit only on the crate, not in the language.** Turned down: a document
that the language accepts and the crate refuses is a document a caller cannot
tell is good until it has a crate that says so, and two tools reading the
same file would disagree about whether it is valid. The limit is what the
language says.

**No limit at all.** Turned down: what happens today is a failure inside an
allocation, which panics or aborts depending on how it failed, and the crate's
rule is that no failure is a panic and every failure is a `DocumentError`
that says where.

**A limit sized to the screen.** Turned down: the language does not know what
a screen is, and a picture drawn on a big screen and a small one is the same
picture. `1024` is the most any picture may be, whatever draws it.

## Decisions

- The number is `1024`: `1024` is the most a picture may be across or down.
  A picture of `1024` by `1024` is allowed and one of `1025` by 0 is not.
- The limit is about the picture's size, not about a frame's: a picture is
  what the language describes, and a frame is exactly as big as the picture
  it was drawn from.
- A size the document writes down is refused while it is read, as a
  `JsonParseError`: the `width` and `height` of a `composition`, the
  `width` and `height` of a `clip`, and a `sprite`'s rows and cells. A size
  that follows from the pictures a document names is refused while the
  document is checked, as a `DocumentError`: a `tilemap`'s cells times its
  cell size. The name of that `DocumentError` variant is the
  implementation's to choose.

## Open questions

None.

## Outcome

Adopted. `Size` keeps its `width` and `height` private, with `Size::MAX = 1024`,
`Size::new` and `width()`/`height()` to read them back. A size written in a
document is refused while it is read, as a `JsonParseError`: the `width` and
`height` of a `composition`, the `width` and `height` of a `clip`, and a
`sprite`'s rows and cells. A size that follows from the pictures a document
names is refused while the document is checked, as
`DocumentError::SizeOverLimit { item, size }`: a `tilemap`'s cells times its cell
size. The tests for the limit use a 32 by 32 tile and 32 or 33 cells rather
than a 1024 by 1024 tilemap, so they stay quick.
