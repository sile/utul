# Plan: Implement the parser and the evaluator

## Goal

The `utul` crate is a library that reads a utul document and draws it, and the
parts of the specification it covers are written in code, not left to the
tool:

- `utul::Document::parse` takes the text of a document and returns it as items,
or the errors below; what it returns can be written back as the same
document.
- A document that another document names with `name@path` is read through a
function the caller supplies, so the library never touches the filesystem.
Everything that `SPEC.md` calls an error is reported as an error, and nothing
it allows is refused.
- The pictures of a document have the size and the length (in units) the
specification gives them, including the LCM rule for a combination.
- `utul::frame` draws a `rendering` at a given time into a buffer of RGBA
pixels: palettes, tints, classes, positions, clipping and looping all as
`SPEC.md` says. The same rendering and time give the same pixels every time.
- Writing a picture (a PNG, a window) stays outside the crate.

The three `rfc` items still open in `backlog/open/` are not part of this: what
this plan covers is what `SPEC.md` says today, and an accepted proposal is
another step added when it is settled.

## Steps

- [ ] Settle the public API of the crate, including which functions take a
reader for other documents and how errors are reported (see this plan's
Notes, step 1).
- [ ] Depend on `nojson` for the text and no other crate, add the project
defaults of the conventions (`#![warn(missing_docs)]`,
`#![forbid(unsafe_code)]`, `include`, `.cargo/config.toml`), and have
`cargo build` pass.
- [ ] Parse the document itself: the JSONC array, the version header and its
rules, the object with a `type`, unknown keys as errors, one namespace, and
why a name may not hold `@`.
- [ ] Parse every item and every op: `sprite`, `composition`, `transformation`
and `clip`, `alias`, `tilemap`, `timeline`, `palette`, `tint`, `rendering`.
Each item type has the members and the validation of its section of `SPEC.md`.
- [ ] Resolve names into references: `name@path` split at the first `@`, the
namespace as written in the document, and every reference followed through
`alias` chains with cycles reported as errors.
- [ ] Read other documents: call the caller's reader for each path, cache a
document read once, and report a document that reaches itself as an error.
- [ ] Compute what a picture is: its size and its length for every item type,
including the LCM of a composition and of a tilemap, the length-0 rule, and
whether `start` is allowed on a picture in a timeline.
- [ ] Settle the form of the frame buffer: its size, its pixel type and the
state a drawn frame is in (see this plan's Notes, step 8).
- [ ] Draw a `sprite` into a frame: the ink/blank cell, the palette painting
order, and the colours of a palette that is not given.
- [ ] Draw over space: a composition's positions, the negative ones, clipping
to the canvas, and a nested composition's own clipping; a tilemap's cells and
its cell size.
- [ ] Draw a `transformation` and its `clip` op onto the already clipped
picture.
- [ ] Draw a `timeline` at any time:
- [ ] its length and looping of a `duration` past the end of the picture;
- [ ] `start` into a picture with time of its own;
- [ ] the timeline's own looping inside a composition.
- [ ] Draw a `tint`: every sprite in the subtree carries the mark, and nested
tints carry all their marks.
- [ ] Draw a `rendering`: its `palettes` joined into one painting order, its
`timescale`, and `repeat` true and false.
- [ ] Test the crate from `tests/`: a valid document for every item and every
op; a document per error in `SPEC.md`; the worked example of `tint` in
`SPEC.md` drawn pixel by pixel; and a document that writes, reads and writes
again. Properties (with `noprop`) where the rule is "for any": e.g. a
`clip` result has the rectangle's size.
- [ ] Write the crate docs and the `README.md` example so a reader can read
and draw their first document with nothing but the crate's own docs.

## Notes

The order is bottom-up on one axis and end-to-end on the upper one: the
parser has nothing to depend on, the evaluator needs the parser, the frame
needs the evaluator. Once the frame form is settled, steps 9-15 are one
sitting each and can be taken in any order, because every one of them draws
into the same frame.

The general pieces are finished before the first pixel is drawn: no step
in this plan draws before the picture's size and length are known.

1. **The public API** is settled in an item of its own. The open questions
   are: is a `Document` a value that owns its items, or a builder? How does
   a caller say which document is which, when the same path might be read
   from two documents? Is the reader `Fn(&str) -> Option<String>` always, or
   also a trait the caller implements? Does an error carry the place it was
   found (the item's name, the op, the path, the key)?
   The conventions ask that a library leave policy to the caller, so a
   reader supplied by the caller and no filesystem in the crate is the
   default position; a helper for files belongs to the tool.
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
8. **The frame form** is settled in an item of its own. The open questions
   are: `width x height` with the rendering's picture size, `[u8; 4]` in RGBA
   and the background or not, or a `Vec<u8>` of one channel?
   The convention against a hidden policy says: no palette is no colours
   chosen, so the frame must say what an unset pixel looks like rather than
   pick one.

## Outcome
