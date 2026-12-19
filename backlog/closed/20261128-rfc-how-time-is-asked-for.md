# RFC: How time is asked for

## Summary

Settle how a caller gets the frame of a picture that lasts more than one
turn. It is split off
`20261128-rfc-the-public-api-of-the-crate`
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

### The crate holds no clock

A moment is named by the caller, in turns, the unit every length in the
language is counted in. The crate keeps no clock of its own: it is handed
which turn to draw and hands back that turn's pixels. A call that is handed
the same turn twice gives the same frame twice, and the turns may be asked
for in any order, so a caller may rewind, stop or run ahead.

The alternatives recorded in *Alternatives* below were both turned down for
this: a clock inside the crate would turn the library from a set of
checked documents into something that changes as it is drawn, and a clock
fed by the time passed since the last frame would keep that state in the
crate all the same.

A rendering is not marked still or moving. A document does not say: a
rendering names a picture, and the picture's length says whether it moves.
A caller that wants to know reads the length and finds it one.

The language does not say whether a rendering is still or moving, and it is
not added: a still picture is a picture of length one, and the length is
already there to be read. A document that said it too would say the same
thing twice, and could say it wrong.

### Seconds are the caller's business

A turn is not a second, and the crate does not convert between them. A
second is what `timescale` turns into turns, and a caller that counts in
seconds reads the rendering's `timescale` itself and works out which turn a
moment falls on. The crate is handed the turn, and only the turn.

A rendering keeps only what the document says: its name, its `item`, its
`palettes` and its `timescale`. The size and the length of the picture it
names are not among them, because they are not written down but worked out,
and a rendering whose `item` was changed would go on carrying the size of
the old one. An editor changes the `item` and leaves the rest alone often
enough that this would go wrong the first time it happened.

So a caller that counts in seconds asks for the length on its own, as it
asks for a picture's shape through `get_picture_info`: the rendering gives
the `timescale` and the `item`, and the picture the `item` names gives the
`size` and the `duration`. A call that hands back both at once, a rendering
and the shape of its picture, was turned down for leaving the shape stale
beside a rendering that can change; see *Alternatives*. A caller that runs
the turns round and round works out from the `duration` that it goes back
to the start, because the crate never counts past the end: it is handed a
turn already counted around. Whether to loop, stop, or rewind is whatever
draws; the crate does neither.

A turn past the end is an error, for now. The caller knows the length
before it asks (it asks for a picture's shape through `get_picture_info`),
and the drawing call checks that the turn is inside `0..duration` and
answers [`DocumentError::TickPastEnd`] when it is not. It is not counted
around inside the crate: a caller that loops counts the turn around itself,
and a caller that stops gets the error it expects. Counting around here
would hide a caller that forgot to loop, and a caller that does not loop
would have no way to ask for a turn past the end at all.

Nothing more is settled here about the call that draws. Its name, its
arguments and whether it hands back a frame or draws into one are for
`20261128-rfc-the-public-api-of-the-crate`
to settle, together with
[20261212-rfc-what-a-sprite-is-drawn-with](../closed/20261212-rfc-what-a-sprite-is-drawn-with.md);
this RFC settles only that the turn is among those arguments and that a
still picture takes the same call as a moving one, a still picture being one
of length one. The frame carries only its pixels, and no moment, because the
caller that asked for it already knows the turn it asked for.

## Alternatives

**A clock inside the crate**, a call that takes nothing and advances on its
own. Turned down: it would make the library, a set of checked documents,
into state that changes as it is drawn, and a frame could not be asked for
twice, rewound or run ahead.

**The time passed since the last frame.** Turned down: the sum of what was
passed still has to be kept somewhere, so the crate holds a clock all the
same, and a caller that draws two renderings cannot hand the same moment to
both without keeping its own sum regardless.

**A value that holds a rendering and the shape of its picture at once.**
Turned down: a rendering is the thing an editor changes, and the shape is
worked out from the `item` it names, so a value that holds both would go on
carrying the shape of an `item` that had since been changed. The shape is
asked for on its own instead, as a picture's shape already is.

**Passing a moment to every painting**, so that a still frame and a moving
one are one call. Rejected in
`20261128-rfc-the-public-api-of-the-crate`:
a still picture has no moment to speak of, and a call with a parameter that
is always the same is a call that is wrong for its commonest use. This RFC
settles it the other way: every picture lasts at least one turn, so every
painting takes a turn, and a still picture is the one that lasts one.

## Open questions

None left. The two questions the first draft left open are settled above:
the language does not mark a rendering still or moving (the length says
it), and drawing round and round is left to whatever draws, which counts a
turn past the end around before asking; the crate refuses a turn past the
end with [`DocumentError::TickPastEnd`].

## Outcome

The RFC is accepted: the turn is counted in turns, passed by the caller and
checked to be inside `0..duration`, and the rendering keeps only what the
document says. `Library::render` takes the rendering's name and the turn
and gives back `Result<Frame, DocumentError>`, as
`20261128-rfc-the-public-api-of-the-crate`
settles.
