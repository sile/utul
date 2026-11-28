# RFC: Add flip, rotate, and scale ops to a transformation

## Summary

Give `transformation` the ops it needs to do more than cut a picture: `flip`
(horizontal or vertical), `rotate` (by a right angle), and `scale` (by a whole
number). The `ops` array already exists, so this adds ops to it rather than
changing the shape of anything.

## Motivation

The only op today is `clip`, so a sprite facing right is redrawn as pixels if
the same shape is wanted facing left, and a picture wanted twice as large is
redrawn by hand. `transformation` is there for exactly this: deriving a
picture from another instead of writing it out again. The one op makes the
item look like a special case for cutting rather than the general tool it is
meant to be.

## Design

Three new ops, each an object with an `op` key, as `clip` is:

```jsonc
{"op": "flip", "axis": "horizontal"}
{"op": "rotate", "turn": 1}
{"op": "scale", "factor": 2}
```

- `flip` takes `axis`, either `"horizontal"` or `"vertical"`, and has no
  other member. The size is unchanged.
- `rotate` takes `turn`, a whole number of right angles clockwise: 0, 1, 2 or
  3. 0 gives the picture unchanged. 1 and 3 swap width and height; 2 does
  not.
- `scale` takes `factor`, a positive whole number (1 or more). Each cell
  becomes a square of that many cells; the result is `width x factor` by
  `height x factor`. Fractional scaling is left out: it would need a rule for
  choosing which cell wins, and that rule belongs to a separate proposal.

Ops still apply in the order they are written, and the result is a picture
like any other.

## Alternatives

One op with a single `op` name per direction, such as `flip-horizontal` and
`flip-vertical`. Rejected because a key that only ever takes two values is a
key that could be an `axis`, and the op list is the place to keep the number
of names down.

`rotate` in degrees rather than right angles. Rejected because every other
size in the language is a whole number of cells, and an arbitrary angle would
have to say how it resamples, which is the same problem as fractional
scaling.

Scaling with separate `width` and `height` factors. Left open rather than
rejected: it is the same op, and taking one factor first does not rule out
the other later.

## Open questions

- Should `scale` take a `factor` of 0? No: a picture 0 wide is better said as
  a composition of that size, and 0 would also make the result's size depend
  on the op in a way that other ops do not have.
- Is `flip` worth an op of its own if `rotate` twice plus one flip is the
  same? Yes: writing what is meant beats writing a combination that happens
  to equal it.

## Outcome
