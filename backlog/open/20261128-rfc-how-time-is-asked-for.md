# RFC: How time is asked for

## Summary

Settle how a caller gets the frame of a picture that lasts more than one
turn. It is split off
[20261128-rfc-the-public-api-of-the-crate](20261128-rfc-the-public-api-of-the-crate.md)
because that RFC settles a still painting -- a document, a rendering and the
pixels -- and a picture that moves raises questions a still one does not.

## Motivation

A document holds pictures of any length: a sprite lasts one turn, a timeline
is as long as the turns it holds, and a composition is as long as the longest
thing in it. So "the frame" is not one thing: the same rendering at two
moments is two pictures. A caller drawing a screen has to say which moment
it wants, and the shape of a still painting has no place to say it.

The questions are entangled: a moment cannot be named before it is settled
whether time is counted in turns or in seconds, and what happens past the
end decides whether a moment past the end means anything at all.

Whether a picture is drawn once or round and round is settled outside the
language: a rendering no longer says (see `SPEC.md`, *`rendering`*). So this
RFC settles it as part of who holds the clock.

## Design

To be settled. The questions:

- Is a moment named by the caller, or counted by the crate? A caller may
  hand in the time passed since the last frame, or the crate may keep a
  clock.
- In what unit? A turn, as every length in the language is counted, or a
  second, which is what `timescale` converts to.
- What happens past the end? A call that is asked for a moment past the
  picture's length: is it an error, the last turn over and over, or a turn
  counted around again?
- Does a still picture take the same call as a moving one, with nothing to
  say about time, or does it have a shape of its own?
- Is a rendering marked as still or moving at all? A document does not say:
  a rendering names a picture, and the picture's length says whether it
  moves. A caller that wants to know reads the length and finds it one.
- Does the frame carry the moment it was drawn at, or only its pixels?
  [20261128-rfc-the-form-of-a-drawn-frame](../closed/20261128-rfc-the-form-of-a-drawn-frame.md)
  settles the rectangle; a frame that moves may want to say which moment it
  is.

## Alternatives

**Passing a moment to every painting**, so that a still frame and a moving
one are one call. Rejected in
[20261128-rfc-the-public-api-of-the-crate](20261128-rfc-the-public-api-of-the-crate.md):
a still picture has no moment to speak of, and a call with a parameter that
is always the same is a call that is wrong for its commonest use.

## Open questions

- Should the language say that a rendering is still or moving, rather than
  leaving it to be read from the length?
- Does drawing a picture round and round belong to the crate (a switch of
  its own), or to whatever draws it? The language says neither.

## Outcome
