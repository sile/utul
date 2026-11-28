# utul

A language / file format for describing pixel art.

- JSONC (JSON with comments): a document is an array of *items*.
- Every item is an object whose `type` names it.
- Items are named and referred to by name.
- Edited and rendered with `utu` (the tool that lives outside this crate).


## Where things are

- [`SPEC.md`](SPEC.md) — the language itself: every item, every rule. This
  is the authority; what is being considered is not.
- [`backlog/`](backlog/) — what is being considered. Proposals for changes to
  the language live there until they are settled, and only then does
  `SPEC.md` change. The specification never points at the backlog.


## Status

The format is at `0.1` and is being designed. Documents say their version in
their first element (see *Version* in `SPEC.md`), and an implementation reads
only the versions it knows.

Settled:

- the shape of a document, and the version header
- referring to other documents (`name@path`)
- `sprite`, `composition`, `transformation` (with `clip`), `alias`,
  `tilemap`, `timeline`, `palette`, `tint`, `rendering`
- how time combines (LCM)

Still open: more `transformation` ops (flip / rotate / scaling), an op that
changes the tempo of a timeline, and how versions from `1.0` on are read. The
colour model beyond ink/blank is not written down anywhere yet.
