# Plan: Implement the parser and the evaluator

## Goal

The `utul` crate is a library that reads a utul document and draws it, and the
parts of the specification it covers are written in code, not left to the
tool:

- `utul::Document::parse` takes the text of a document and returns it as items,
or the errors below; what it returns can be written back as the same
document.
- A document that another document names with `name@path` is read by the
caller and handed in as a document, so the library never touches the
filesystem. Everything that `SPEC.md` calls an error is reported as an error,
and nothing it allows is refused.
- The check of the whole -- the document, the documents it names, every name
defined, every cycle refused, every size and length agreeing -- is a call of
its own, and asking for a frame runs it too.
- The pictures of a document have the size and the length (in units) the
specification gives them, including the LCM rule for a combination.
- `utul::frame` draws a `rendering` at a given time into a buffer of RGBA
pixels: palettes, tints, classes, positions, clipping and looping all as
`SPEC.md` says. The same rendering and time give the same pixels every time.
- Writing a picture (a PNG, a window) stays outside the crate.

What this plan covers is what `SPEC.md` says today, and a proposal that is
accepted later is another step added when it is settled. The two proposals
this plan already waits on are named in its steps:
[20261128-rfc-the-public-api-of-the-crate](../closed/20261128-rfc-the-public-api-of-the-crate.md)
for steps 1 and 5, and
[20261128-rfc-the-form-of-a-drawn-frame](../closed/20261128-rfc-the-form-of-a-drawn-frame.md)
for step 8. Their designs are decided after this plan is written, so these
steps are written against what the proposals say, and are rewritten if one of
them is turned down.

## Steps

- [x] Wait for
  [20261128-rfc-the-public-api-of-the-crate](../closed/20261128-rfc-the-public-api-of-the-crate.md)
to be accepted, then build the crate's modules on the API it decides.
- [x] Depend on `nojson` for the text and no other crate, add the project
defaults of the conventions (`#![warn(missing_docs)]`,
`#![forbid(unsafe_code)]`, `include`, `.cargo/config.toml`), and have
`cargo build` pass.
- [x] Parse the document itself: the JSON array, the version header and its
rules, the object with a `type`, unknown keys as errors, one namespace, and
why a name may not hold `@`.
- [x] Parse every item and every op: `sprite`, `composition`, `effect`
and `clip`, `alias`, `tilemap`, `timeline`, `palette`, `tint`, `rendering`.
Each item type has the members and the validation of its section of `SPEC.md`.
- [x] Resolve names into references: `name@path` split at the first `@` as
`ItemRef::External`, the namespace of one document as written, and a lookup
that follows `alias` chains. The check of the whole follows every reference
through the documents it was given and reports a name that is not there and
a cycle as errors, in the form the API item
([20261128-rfc-the-public-api-of-the-crate](../closed/20261128-rfc-the-public-api-of-the-crate.md))
decides.
- [x] Check the whole: take the document and the documents it names, find the
path a reference names among them, report a path that was not handed in, and
report a document that reaches itself. The frame step calls this same check
before it draws. This step is taken in three goes, so that each can be
written, tested and read on its own:
  - [x] The names and the types: every reference finds an item, the item it
  finds is of a kind the reference allows (a picture for a placement, a
  `tint` for `palette.colors[].tint`, a `palette` for `rendering.palettes`),
  an `alias` chain ends without a cycle, and a document does not reach
  itself. `check` is `Document::check(&self, library: &Library) ->
  Result<(), DocumentError>`, and `Library::add` runs it too.
  - [x] Sizes: a `tilemap`'s tiles all have one size, a `timeline`'s
  pictures all have one size, and a `clip`'s rectangle is taken as written.
  - [x] Lengths: a `timeline`'s `start` is within the picture it starts in,
  and a combination's length is the LCM with the length-0 rule. Every picture
  lasts at least one tick now that nothing is timeless: a `sprite` is one
  tick, and a picture a combination holds is never zero ticks long, so there
  is no separate rule for `start` on a picture with no time of its own.
- [x] Compute what a picture is: its size and its length for every item type,
including the LCM of a composition and of a tilemap, the length-0 rule, and
whether `start` is allowed on a picture in a timeline.
- [x] Wait for
  [20261128-rfc-the-form-of-a-drawn-frame](../closed/20261128-rfc-the-form-of-a-drawn-frame.md)
to be accepted, then give the crate the frame type it decides and write the
tests that go with it.
- [x] Draw a `sprite` into a frame: the ink/blank cell, and the colours a
palette that is not given starts from. `Sprite::to_frame` takes the two
colours it is handed, and `Colors::default()` is the black ink and clear
blank a painting starts from, as `SPEC.md` says in *Palette*. The palette
painting order and a tint are not this step: they wait on how a tint is
recognised (note 9), and are what the next step draws.
- [x] Draw over space: a composition's positions, the negative ones, clipping
to the canvas, and a nested composition's own clipping; a tilemap's cells and
its cell size.
- [x] Draw an `effect` and its `clip` op onto the already clipped
picture.
- [x] Draw a `timeline` at any time:
- [x] its length and looping of a `duration` past the end of the picture;
- [x] `start` into a picture with time of its own;
- [x] the timeline's own looping inside a composition.
- [x] Draw a `tint`: every sprite in the subtree carries the mark, and nested
tints carry all their marks.
- [x] Draw a `rendering`: its `palettes` joined into one painting order.
`timescale` is not a thing the drawing does: a turn is not a second, and the
crate does not convert between them -- a caller that counts in seconds reads
the rendering's `timescale` itself
([20261128-rfc-how-time-is-asked-for](../closed/20261128-rfc-how-time-is-asked-for.md)).
- [x] Test the crate from `tests/`: a valid document for every item and every
op; a document per error in `SPEC.md`; the worked example of `tint` in
`SPEC.md` drawn pixel by pixel; and a document that writes, reads and writes
again. Properties (with `noprop`) where the rule is "for any": e.g. a
`clip` result has the rectangle's size. The drawing is tested end to end in
`tests/draw.rs` and the write-read-write in `tests/roundtrip.rs`.
- [x] Write the crate docs and the `README.md` example so a reader can read
and draw their first document with nothing but the crate's own docs. The
example is in `README.md` and is compiled as a doctest from `src/lib.rs`
(`#[cfg(doctest)] #[doc = include_str!("../README.md")]`).

## Notes

The order is bottom-up on one axis and end-to-end on the upper one: the
parser has nothing to depend on, the evaluator needs the parser, the frame
needs the evaluator. Once the frame form is settled, steps 9-15 are one
sitting each and can be taken in any order, because every one of them draws
into the same frame.

The general pieces are finished before the first pixel is drawn: no step
in this plan draws before the picture's size and length are known.

1. **The public API** is
   [20261128-rfc-the-public-api-of-the-crate](../closed/20261128-rfc-the-public-api-of-the-crate.md):
   the shape of `Document`, how a caller hands over other documents, and
   what an error carries. What this plan needs from it is only that the crate
takes no policy of its own: a caller supplies the text of another
document and no filesystem lives in the crate. A helper for files belongs
to the tool.
2. **`nojson`** is the only dependency, for the text: comments, the array,
   `⬛` in a string, and errors that say where. Nothing else is added: the
   LCM is a few lines, the palette's order is a `Vec`, and a pixel is four
   `u8`s.
3. **No `unsafe`.** The crate's root holds `#![forbid(unsafe_code)]`, so a
   step that needs `unsafe` has to say why before it is written.
4. **A flat `src/`**: `lib.rs` re-exports `document`, `item` (or the module
   each item type gets), `error`, `screen`/`frame`, `draw`, `size`, `time`,
   and each module is a file next to `lib.rs`. The directory layout is not
   the point of this plan; start flat.
5. **The specification is the test oracle.** A rule in `SPEC.md` that no
   test covers is a rule the code may not have, so the last step must
   walk through `SPEC.md` section by section rather than count tests.
6. **What is most likely to be wrong** is not the parser but the two things
   `SPEC.md` states in a sentence: the painting order of palettes and
   tints, and time combining by LCM with the length-0 rule. Both deserve a
   careful test as they are written, not a test invented from the code.
7. **The step to cut** if the plan is too big is 8-15 (the frame): the
   parser and the evaluator on their own are worth shipping, and a tool can
   draw what the crate knows, slowly, until the frame comes. Cutting it is a
   new plan that cites this one, not a closed step.
8. **The frame form** is
   [20261128-rfc-the-form-of-a-drawn-frame](../closed/20261128-rfc-the-form-of-a-drawn-frame.md):
   its size, its pixel type, and the state of a pixel nothing has painted.
   The convention against a hidden policy is what it has to answer: no
   palette is no colours chosen, so the frame must say what an unpainted
   pixel is rather than pick a colour.
9. **Matching a tint needs one more answer.** A palette rule's `tint` is an
   `ItemRef`, and a `name@path` written in one document and the same item
   named from another are written differently while being the same item. So
   whether a rule matches a sprite cannot be answered by comparing the
   written reference, and the tint part of the drawing waits on a proposal
   that settles how a tint is recognised: by the name alone, by the reference
   as written, or by a position the library has resolved
   ([20261214-rfc-how-a-name-is-told-apart-once-resolved](../closed/20261214-rfc-how-a-name-is-told-apart-once-resolved.md)).
   Drawing a `sprite` into a frame is not one of those parts: a sprite is
   drawn with the two colors it is handed
   ([20261212-rfc-what-a-sprite-is-drawn-with](../closed/20261212-rfc-what-a-sprite-is-drawn-with.md)),
   so `Sprite::to_frame` stands whether or not the tint is decided. What
   waits is which colors are passed in.

## Outcome

The parser, the evaluator and the drawing are in, and the tests say so from
`tests/`: every item and every op, every error `SPEC.md` names, the `tint`
worked example drawn pixel by pixel, the write-read-write roundtrip, and the
property tests with `noprop` (a `clip`'s size, `Library::draw`'s loop and
determinism, a document writing back what it read). `Library::draw` takes a
`&Rendering` and a tick and returns a `Frame`; the check of the whole runs in
`Document::check` and in `Library::add`. The crate's docs and the `README.md`
example are the doctest `src/lib.rs` compiles.

Two steps are not drawn by the crate, as the notes above say: `timescale` is
not something the drawing does, and a filesystem is the tool's, not the
crate's.
