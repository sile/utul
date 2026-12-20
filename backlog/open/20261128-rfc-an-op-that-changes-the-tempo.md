# RFC: An op that changes the tempo of a timeline

## Summary

Add a time op to `effect` that stretches or squeezes a timeline: a
`timeline` written at the granularity that was natural to write is brought to
another tempo when it is combined with others, instead of being rewritten.

## Motivation

A walk cycle is naturally 4 units long and a body bob is naturally 6. Put
them in one composition and the length is their LCM, 12, so each is drawn
round two and a half times -- which is fine, since a picture loops. What is
not fine is when the two were meant to stay in step once per turn: then the
4-unit cycle has to be written as 6 units by hand, or the 6-unit one as 4,
and both files stop saying what they naturally say.

A time op would let a timeline keep its natural length and be resampled when
it is used.

## Design

Sketch only; the details are the point of this RFC and are not settled.

An op named `tempo` or `stretch`, inside `effect` (the item renamed
from `transformation` by
[20261219-rfc-rename-transformation-to-effect](../closed/20261219-rfc-rename-transformation-to-effect.md)),
whose subject is a picture with time:

```jsonc
{"op": "tempo", "factor": 2}
```

- It applies to a picture with time only; what it does on a timeless picture
  is one of the open questions.
- The result's length is the source length times `factor`, rounded somehow.
- A factor below 1 squeezes. Whether fractions are written as
  `{"factor": 0.5}` or as a numerator and denominator is open.

The alternative shape -- resampling at the point of use, as a member of the
composition element or of the frame, rather than as an op -- is the one to
settle first, since it changes where the picture lives.

## Alternatives

Resampling where the picture is used (an element of a composition, a frame of
a timeline). Rejected for now because the same resampled picture would then be
written twice, and because `effect` (the item renamed from `transformation`
by
[20261219-rfc-rename-transformation-to-effect](../closed/20261219-rfc-rename-transformation-to-effect.md))
already exists as the place for
"the same picture, derived differently".

A `timescale` on a picture itself. Rejected: it would make every item carry a
number that says how fast it means to run, which is what the renderer decides
(see `rendering`), not the picture.

## Open questions

- How is a fractional factor written? (`0.5`, or `{"factor": 1, "divide": 2}`)
- What happens when the source length times the factor is not a whole number
  -- round up, round down, or refuse?
- Does a timeless picture take the op with no effect, or is it an error?
- Is the op about speed at all, or only about length? A timeline twice as
  long is not the same as one played half as fast, and the language has no
  "played at speed" today -- only lengths.

## Outcome
