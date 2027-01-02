# A sideways swipe that goes back or forward

**State: open** (T548). Nothing of it is built. How it looks is the owner's to choose, in a design
round (T973).

The mouse's two buttons are built ([commands.md](../commands.md)).

**In short**

- **Two fingers sideways on a touchpad** run the same Back and Forward commands as the mouse's
  buttons. An app writes nothing more.
- **Scrolling comes first.** If anything under the pointer can still scroll that way, the stroke
  scrolls it, to its end and no further. Only a new stroke, begun when nothing can move, is a swipe.
- **It counts when the fingers lift**, and can be taken back until then.
- **Proposed look: an arrow that comes in at the window's edge** and shows when lifting will count.
  The page stays still. The other two looks are below, with what each costs.

## Scroll or swipe

One decision a stroke, when it has moved 4 pt sideways or up and down, and never changed. The stroke
is a swipe when all of these hold; otherwise it scrolls as it does today. A stroke that ends before
4 pt swipes nothing.

1. **It goes sideways.** Its movement since it began is more sideways than up or down.
2. **Nothing under the pointer can move that way.** Every area there that scrolls sideways is at its
   end in that direction already. A stroke that reaches the end on its way stretches there, as now.
3. **The command can run.** The window has an enabled Back (or Forward), as its last published
   commands say. Otherwise the stroke does what it does today.
4. **Nothing is in the way:** no button held, no menu or popover open.

Rule 2 is AppKit's own, from its documentation: scroll events go on to swipe tracking only when the
content "is already at the edge of the scrolled direction when the scroll gesture begins"
([wantsScrollEventsForSwipeTracking](https://developer.apple.com/documentation/appkit/nsresponder/wantsscrolleventsforswipetracking(on:))).

**Until it is judged, a list waits for nothing.** While the stroke goes more up and down than
sideways, its movement scrolls as it comes. While it goes more sideways, it is held back, and given
to the scrolling in one step if the stroke then turns out to scroll, so that nothing is lost. When it
turns out to be a swipe, what had already scrolled is left where it is, with no glide and no stretch.
A sideways stroke that cannot swipe (something under the pointer has room, or the command cannot run)
is judged at once. The travel a swipe tells the app counts from the stroke's beginning.

**Why 4 pt.** The first point or two of a stroke often go another way than the rest. Of 351 sideways
and 3,179 vertical recorded strokes, judged at the first movement 23 sideways ones were taken for
scrolling and 10 vertical ones for a swipe; judged at 4 pt, 12 and 4, about 17 ms later. Holding every
stroke back until then would have made 83% of vertical strokes start late; holding only while they go
sideways delays 0.3% of them. A list moves by at most 2 pt before about 1 swipe in 28.

**The mistake to fear is going back while scrolling down.** Some vertical strokes still begin
sideways for more than 4 pt, so what counts has a rule of its own, below.

**The renderer is asked for one call** (`patches/rune/proposed/wheel-declined-but-heard.md`): an
element's wheel handler lets a movement scroll, the renderer picking what scrolls, and still hears the
stroke. Forwarding the movement to a viewport that the element names could not pick as the renderer
does: nested lists, a list at its end, a popup.

## When it counts

The first values to try. None is measured: they are for the owner's hand on the laptop.

| | Value | Why |
| --- | --- | --- |
| Distance that arms it | 120 pt of travel | far enough not to happen by accident; the same in a small and a large window |
| Travel back that disarms it | 20 pt under that | so that it does not flicker at the line |
| A short, quick swipe | 40 pt, if the fingers lift at 600 pt/s or more, the same way | a flick is how people do it once they know it |
| Mostly sideways, at the lift | at least twice as far sideways as up or down | drops the vertical strokes that began sideways |

- **At the lift, once.** Nothing runs before, and one swipe is one step, however long.
- **Taking it back.** Move the fingers back under the line and lift. Escape, a button or a third
  finger ends it with nothing run. So does the command becoming disabled.
- **Resting fingers change nothing.** Armed stays armed, and the lift counts.
- **A tap as it arms.** On a Mac the trackpad taps once as the arrow shows that lifting will count
  (the prototype, T973). It taps again only after the fingers have gone back under the line.
- **Which way.** Fingers to the right go back, as if pulling the page aside to see the one before it.
  It follows the scroll direction setting, and turns round in a language written from right to left.

These are points after the compositor's curve, which damps slow strokes and amplifies fast ones. So
120 pt is more finger travel in a slow swipe than in a quick one. Millimeters of finger would be
better; they come with the scroll protocol for our own apps (D222, stage 4).

## What it looks like

The owner's choice. Each has to say three things while the fingers are down: that it is a swipe and
not a scroll, which way it goes, and whether lifting now will count.

- **A. An arrow at the edge** (proposed). A small round button with the arrow comes in from the edge
  with the fingers, and fills when the swipe is armed. The page changes on the lift, at once, as with
  the key. It works in every app as it is.
- **B. The page follows the fingers**, with the page before it underneath, as in a phone's apps. The
  most direct. It needs the page before to be drawn at the first movement, so the app must keep it
  or we must keep a picture of it, which can be out of date. It also makes the content slide.
- **C. The page gives a little.** It moves up to about 40 pt with the fingers, the arrow in the gap,
  and springs back as the page changes. Between the two, and needs nothing of the app.

Why A first: the header round so far has the title change in place and the content not slide (T545).
B is the only one an app must do work for, and can be added later for apps with pages.

## What an app's author gets

Nothing to write: a handler of `Back` with a right `isEnabled` is enough.

- **Files:** Back and Forward walk its history. Nothing in its window scrolls sideways today, so a
  swipe works anywhere in it.
- **A canvas or a map** that moves every way has no end to be at, so it keeps every stroke.
- **A web page** scrolls inside its own engine. With `hasFreeStrokes` on its `<WebView>`, a stroke that nothing in
  the page can use goes on to the swipe around it, by the rule above
  ([web-view.md](../web-view.md#a-sideways-stroke), "A sideways stroke").

## How it is built

- **Decided and drawn on the interface thread,** from the commands the window last published. So the
  arrow follows the fingers even while the app is busy, as a scroll does.
- **The app is told at the lift,** with the same `navigate` event as the mouse's buttons. The protocol
  does not change for A or C.
- **The renderer** hands the window's root each stroke before anything scrolls, and lets it keep the
  whole stroke. Missing: asking whether an area under the pointer still has room sideways.
- **macOS:** the same code, on the fingers' own events, only when the person has the system's setting
  for it on (AppKit's `isSwipeTrackingFromScrollEventsEnabled`). The system's three-finger swipe
  comes as the mouse's buttons already.
- **Our desktop:** a switch in the touchpad's settings, on by default. Three and four fingers stay with
  the desktop, for its own gestures.
- **Other toolkits' apps** are not concerned: they have swipes of their own, and the compositor goes on
  sending them scrolls.

## Checks

- Every recorded vertical stroke replayed over a page with Back enabled: none goes back.
- Strokes over a sideways list: with room, reaching the end on the way, and begun at the end.
- Each value of the table from both sides of its line, and each way of taking it back.
- Back disabled, a menu open, a button held, the app busy for a second.

## For the owner

1. The look: A, B or C, seen in the canvas with a page that goes back and forward.
2. The distance, tried on the laptop: the values above are a start.
3. On by default on our desktop? Proposed: yes.
