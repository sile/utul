# RFC: What a timeline of length zero draws

## Summary

Settle what a picture does when something it holds has length 0: an empty
`timeline`, a `timeline` whose `duration`s add up to 0, or a `composition` or
`tilemap` built only from such things. Today `SPEC.md` says such an element
is left out of the LCM and "never drawn anyway" (see *Length of a
combination*), and says a frame with `duration` 0 "shows nothing". That rule
is enough for length, and silent about pixels: what is painted when a
length-0 picture is placed in a composition, used as a tile, or put in a
frame. This RFC makes that drawing rule explicit.

## Motivation

A document may write a timeline that is empty today:

```json
{"type": "timeline", "name": "blink", "frames": []}
```

or a frame with `duration` 0:

```json
{"type": "timeline", "name": "blink",
 "frames": [{"item": "cat"}, {"item": "cat", "duration": 0}]}
```

and place it in a composition:

```json
{"type": "composition", "name": "scene",
 "width": 4, "height": 4,
 "items": [{"item": "blink", "x": 1, "y": 1}]}
```

What does `scene` draw, and how long does `scene` last? The length is
settled (`blink` is left out of the LCM, so `scene` is 1 tick long), but the
pixels are not. A drawer has to decide whether placing a length-0 picture is
an error, a skip, or a transparent picture, and the three choices give three
different frames -- or an error -- for the same document.

It is the same question in a tilemap (a length-0 picture as a tile) and in
a timeline (a `duration` of 0 on a frame), so the answer has to be one rule
rather than three.

## Design

To be settled. The questions:

- When a length-0 picture is placed in a composition or used as a tile of a
  tilemap, is it an error, skipped, or drawn as a transparent picture?
- When a picture's length is worked out and one of its elements has length
  0, is that element left out of the LCM (as `SPEC.md` says today), counted
  as 1 for the LCM, or an error?
- What does a timeline frame with `duration` 0 show: nothing in those ticks
  (as `SPEC.md` says today), a transparent picture, or an error?
- Does a picture that is only length-0 elements (an empty timeline, or a
  composition of only length-0 placements) have length 1 (as `SPEC.md` says
  today), and if so what does its one frame look like?
- Is "never drawn anyway" in *Length of a combination* the whole rule (a
  length-0 element is skipped), or does it need a sentence about the
  pixels too?
- If `Library::render` is handed a still picture of length 1, tick 0 is
  inside `0..1` and is drawn; a picture of length 0 (an empty timeline drawn
  on its own) has no tick inside that range and answers
  `DocumentError::TickPastEnd` for every tick. Is that the right split: a
  length-0 picture placed inside another is drawn (or skipped), while drawn
  on its own it has no frame to give?

## Alternatives

**Treat a length-0 picture placed in a composition as an error.** It is
consistent with the composition's size and length being worked out from its
elements, but then the same timeline that `SPEC.md` allows (an empty timeline is
allowed; its length is 0) cannot be placed anywhere, and the error would be
reported while drawing rather than while checking, since the length is
worked out, not written down.

**Always draw the first tick of a length-0 picture.** There is no first
tick: the range `0..0` is empty. Picking a tick the length does not have
would make the length and the frame disagree.

**Give every picture a length of at least 1, so a length-0 timeline is a
1-tick transparent picture.** Then nothing is "left out of the LCM" and
"never drawn" goes away. Rejected for now only because it changes the
length rules `SPEC.md` already states, and the length is not the question
here.

## Open questions

- Which of the choices in *Design* is the rule for length 0: skip,
transparent, or error?
- If the rule is to skip a length-0 element, does the element still count
  as a placement for anything else (e.g. a `tint` it holds, or the
  composition's length)?
- If the rule is a transparent picture, does it have the size of the
  picture it replaces (the timeline's frames' size, or the tile's size), or
  the composition's canvas?

## Outcome

