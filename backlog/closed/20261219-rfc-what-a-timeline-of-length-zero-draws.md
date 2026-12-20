# RFC: What a timeline of length zero draws

## Summary

Settle what a picture does when something it holds has length 0: an empty
`timeline`, a `timeline` whose `duration`s add up to 0, or a `composition` or
`tilemap` built only from such things. Today `SPEC.md` says such an element
is left out of the LCM and "never drawn anyway" (see *Length of a
combination*), and says a frame with `duration` 0 "shows nothing". That rule
is enough for length, and silent about pixels: what is painted when a
length-0 picture is placed in a composition, used as a tile, or put in a
frame. This RFC makes that drawing rule explicit: a length-0 picture is
skipped -- it paints nothing and leaves the canvas as it was.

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

A picture of length 0 is skipped wherever it is placed, and paints nothing:

- A length-0 picture placed in a composition, or used as a tile of a
  tilemap, paints no pixel into the canvas. The canvas is left as it was --
  it is not cleared, not turned transparent at that place, and not an error.
- An element of length 0 is left out of the LCM (as `SPEC.md` says today),
  and counted as 1 for the LCM would give the same answer: the length of the
  composition or tilemap is unchanged by it.
- A timeline frame with `duration` 0 shows nothing, as today: it adds nothing
  to the timeline's length and no tick falls in it. There is no picture to
  draw for it.
- A composition or tilemap that holds only length-0 elements has length 1
  (as `SPEC.md` says today): its one frame is the empty canvas at its own
  size, which is what drawing no placements leaves. An empty timeline is
  not covered by that rule: its length is 0, the sum of its `duration`s.
- A length-0 picture is never drawn on its own: `Library::render` of an
  empty timeline is asked for a tick inside `0..0`, which is empty, and
  answers `DocumentError::TickPastEnd`. That is the same as `render` of any
  picture with no tick to draw. Placed inside another picture it is skipped
  instead: a placement is something a drawer can leave out, while a
  rendering asked for a tick has to give a frame or say why not.
- The tint an enclosing picture carries is not applied to a length-0
  picture, because it is not drawn: nothing inside it is drawn, so there is
  nothing to tint.

The sentence "never drawn anyway" in *Length of a combination* is the rule
for pixels too, not only an explanation for the LCM.

## Alternatives

**Treat a length-0 picture placed in a composition as an error.** It is
consistent with the composition's size and length being worked out from its
elements, but then the same timeline that `SPEC.md` allows (an empty timeline is
allowed; its length is 0) cannot be placed anywhere, and the error would be
reported while drawing rather than while checking, since the length is
worked out, not written down.

**Draw a length-0 picture as a transparent picture of its size.** A
length-0 timeline has no frames, so it has no size either: the size of an
empty timeline is not defined by `SPEC.md` (the size rule only says the
frames that exist must agree), so a transparent picture would need a size
rule invented for it. It also makes a placed picture that paints nothing
indistinguishable from a picture that paints transparency, which is not what
"never drawn" says.

**Always draw the first tick of a length-0 picture.** There is no first
tick: the range `0..0` is empty. Picking a tick the length does not have
would make the length and the frame disagree.

**Give every picture a length of at least 1, so a length-0 timeline is a
1-tick transparent picture.** Then nothing is "left out of the LCM" and
"never drawn" goes away. Rejected for now only because it changes the
length rules `SPEC.md` already states, and the length is not the question
here.

## Open questions

None left. The tint question is settled above: a length-0 picture is not
drawn, so nothing inside it is drawn and nothing inside it is tinted either.

## Outcome

The RFC is accepted: a length-0 element is skipped wherever it is placed, and
paints nothing. `SPEC.md` states the rule in *Length of a combination*, in
`composition`'s and `tilemap`'s Rules, and in `timeline`'s Rules for a frame
with `duration` 0.

