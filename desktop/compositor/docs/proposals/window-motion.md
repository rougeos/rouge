# Windows that enter and leave with an animation

The compositor's half of task T1116. It was written before the look was chosen, to say how the
compositor can draw whatever is chosen, for any app's window, ours or not (the look's research:
`kit/docs/proposals/window-animations.md`).

**What was chosen, and what is built.** The owner, 2026-12-27: "Let's go with the standard animation."

- Every window enters with the standard entrance (D229): from 96% of its size and transparent, about its
  middle, in 0.25 s. It leaves the same way back, in 0.2 s.
- Built: steps 1 and 2 of section 11 (`src/leaving.rs`, `src/entering.rs`; the README says how they work).
- Not needed for this look: the tilt (section 8) and the way out of the dock's icon (section 6). Both
  stay here for whoever needs them; minimizing has a round of its own (T1941).
- Not built: an app that dies, with a graphics card (step 5). Its window goes at once.
- Different from what is written below: with reduced motion a window fades in, in 0.15 s, as in the page
  the owner chose from.
- A cost the choice accepts: a window is 7% there in its first frame (section 4).

Claims are marked **(M)** measured as section 10 says, **(R)** read in our source or in Smithay's at
our pin, **(E)** an estimate or a judgement, not tried.

## 1. In short

- **Every app tried can have it**, X11 apps included. A window that its app hides is gone for the
  compositor, and the same window shown again is a new one, with its first picture there (M).
- **It starts in one place**, `map_if_ready` (`src/state.rs`), and ends in three: the window is
  destroyed, its picture is taken away, or its app dies.
- **A window moves as one picture**: its surfaces, frame, shadow, corners, popups and the blur behind
  it, put together at rest and then turned, scaled and faded as a whole.
- **A window that has gone is a last picture of it**, as a closed menu is today (`src/leaving.rs`):
  at most a quarter of a second, within a bound on memory. Nothing finds it under the pointer.
- **The keyboard and the pointer never wait.** For them a window is open from its first picture and
  gone when it goes, as today.
- **The tilt can be drawn by both painters.** With a graphics card it is one shader. In software it is
  about 2 ms a frame for a window of 1200 by 800 at scale 1, and 7 to 9 ms at scale 2 (M).
- **An app that dies vanishes at once in software drawing.** Its picture was in its own memory (R).
- **A window can grow out of the dock's icon** when the person opened it there, and go back to it. The
  compositor knows the press, not where the icon is: the dock has to say (section 6).
- **One thing the look decides: how soon a window can be read.** A fade from nothing leaves it 7% there
  in its first frame (section 4).

## 2. What the compositor sees

Measured on 2026-12-24 (UTC) on a hosted arm64 runner, with our compositor's headless backend, which
said on its log each time a window came or went. Each app opened a window, hid it, showed it again and
closed it, or was closed or killed. One run of each.

| App | Hidden by its app | Shown again | Closed | Killed |
| --- | --- | --- | --- | --- |
| GTK 4 | destroyed | a new window | destroyed | the surface is dead |
| GTK 3 | destroyed | a new window | destroyed | not tried |
| Qt Widgets | destroyed | a new window | destroyed | the surface is dead |
| Electron, first shown at `ready-to-show` | destroyed | a new window | destroyed | the surface is dead |
| X11: GTK 3 | destroyed | a new window | destroyed | destroyed, picture there |
| X11: Electron | destroyed | a new window | destroyed | not tried |
| Chromium | not tried | | destroyed | the surface is dead |
| foot (a terminal) | not tried | | **picture taken away**, then destroyed | the surface is dead |
| An app of our framework | not tried | | destroyed | the surface is dead |

- **"Destroyed"** is `xdg_toplevel.destroy`. Each time, the window was on the screen and its last picture
  could still be read.
- **"A new window"** had another number for the compositor, and came through `map_if_ready` with its
  picture. So nothing separates "opened" from "shown again".
- **"Picture taken away"** is a commit with no buffer. When our `commit` runs, the old picture is
  already gone; in a hook that runs before the commit it was still there.
- **"The surface is dead"**: when we are told, nothing can be read from it any more.
- **X11 apps** go through xwayland-satellite, which outlives them, so a killed one closes in good order.

**Not known from this:** Firefox; an app that hides its window by drawing it transparent. The second is
open for the compositor, so its animation would play unseen.

## 3. When it plays

| Case | What happens |
| --- | --- |
| A window's first picture, first time or shown again | It enters |
| Closed or hidden by its app | It leaves |
| Its app dies | It leaves with a graphics card; at once in software drawing (section 5) |
| Closed while it enters | It leaves from where it is, at the speed it has. No jump, and no wait for the end |
| Shown again while its last picture leaves | The last picture ends at once if it is the same surface; else both play |
| It opens under another window (nobody asked for it) | It enters where it is, under it |
| A dialog | As any window, on its own clock. Its window does not move |
| Several at once | Each on its own clock, within the bounds of section 5 |
| Opens full screen, or leaves from full screen | At once (E) |
| Changes to or from full screen or maximized | Not part of this |
| Under a full-screen window, or off the screen | At once: nobody would see it |
| The launcher is up | The window enters under it. The launcher itself has no animation (`kit/design/launcher.md`) |
| The lock screen is up | At once, and no last picture is made. Pictures still leaving are dropped as it locks |
| Its screen's desktops move (T629) | At once. What is on its way as they begin is at its end: a desktop moves as one picture |
| The person drags or resizes it as it enters | It follows the hand, and the rest of the entrance goes on over that. Taken along to another desktop, it is at its end |

The lock screen is not in the compositor yet. The rule is here so that it is not forgotten: a last picture
is the content of a window, and must never be over a locked screen.

**Reduce Motion** (`Comp::reduced_motion`): no movement and no depth. A window enters at once, and leaves
with the fade that menus have there, 180 ms. The entrance has no fade because that would only show the
window later (E).

## 4. A window is never shown later because of it

The rule is that a window is there, with its content, from its first frame
([D230](../../../../decisions/D230-no-window-opens-blank.md)). Two things follow.

**The clock starts when the first frame is drawn**, never before and never after a wait. The compositor
holds no picture back. The position is worked out from the time, so a slow frame skips part of the way
and does not lengthen it. This matters in software drawing, where the first frame of a see-through window
takes 24 to 51 ms, for its blur (`blur-behind.md`).

**A fade shows the content later, whatever we do.** With the standard spring for things that appear
(0.25 s, D229), fading from nothing:

| | At a 60 Hz screen's first frame | Half there | Nine tenths |
| --- | --- | --- | --- |
| From nothing | 7% | 67 ms | 155 ms |
| From 60% | 63% | at once | 107 ms |
| No fade, only movement and depth | 100% | at once | at once |

This needs the first frame drawn one refresh along the way. Drawn at the very beginning, a fade
from nothing would make that frame empty: a frame lost.

**My lean:** the entrance is movement and depth, with no fade or one from 60% up. A fade from nothing
stays possible; it is a choice against the rule and should be made knowingly.

**A thing to have in view for the tilt.** The same angle moves a tall window much more than a small one.
With 6° about the top edge, seen from 1,200 points, the bottom edge starts this much too high:

| Window's height | Bottom edge | Its width there |
| --- | --- | --- |
| 200 | 4.5 pt | 98% |
| 390 (the canvas entry's window) | 15 pt | 97% |
| 800 | 56 pt | 94% |
| 1,000 | 85 pt | 92% |

So a look that is subtle on a small window is not subtle on a large one. Either the angle gets smaller with
the height, or the distance grows with it. At a distance of three times the height, the bottom edge of
every window starts 4% of its height too high, as in the 390 point one.

## 5. What is drawn

**A window that enters.** `window_framed` (`src/render.rs`) already gives all of a window's parts, front to
back. While it enters, they are drawn into a picture of our own, at rest, and the picture is what is
turned, scaled and faded.

- Nothing can come apart: no seam between the frame and the content, no corner cut in another place.
- A fade is right. Parts faded one by one would show through each other.
- The blur is there for the whole of the motion, as part of the picture (the owner, 2026-12-18: "the blur
  isn't active during the animation. That's a problem."). While the picture is still partly transparent,
  what is behind also shows through it sharp, less and less as it fades in. That is what a fade of one
  picture does, as it enters and as it leaves. The canvas page of this round draws it the same way. What an
  app blurs inside its own surfaces is the renderer's, and stays blurred by a patch of its own (T1123).
- The picture is drawn again only where the app has drawn something new.
- The app is told that its surfaces are shown, as when the screen is composed in two passes (`merged`).
- When it is at rest, the window is drawn as it is today, from the next frame on. Nothing stays behind.

**The blur behind it** is the one for its place at rest, made once and kept, as for a window that stands
still. It moves, shrinks and fades with the window.

- In place, it is a few points off at the ends of a small movement, under a blur of 30 points. That cannot
  be seen (E).
- Out of the dock's icon, the window starts with the colors of the place it is going to, not of the place
  it is at. It is right when it arrives, with no jump. I think it passes unseen at that size and speed (E),
  but it is to be looked at.
- Made again for each frame's place it would be exact, and too dear in software drawing: 3 to 5 ms each at
  scale 1 and 9 to 15 ms at scale 2, measured for a window that is dragged (`blur-behind.md`).

**A window that has gone** is one last picture, kept as `src/leaving.rs` keeps a menu's:

- Made at the moment it goes, as the last frame showed it, with its blur.
- It keeps its place among the windows: over the one that was right behind it. So a window that opens or
  comes forward meanwhile is in front of it, and is never covered by what is leaving.
- It is above no layer: never over the menu bar, the launcher or a lock screen.
- Its app's memory is given back at once. The copy is ours.

**An app that dies** leaves nothing to copy from. With a graphics card, the compositor can hold on to the
textures that the last frame drew, which costs no copy (E: not tried). In software drawing the picture is the app's
own memory, and is gone with it (R). Keeping a copy of every open window for that would cost its size in
memory all the time (3.7 MiB for 1200 by 800 at scale 1), so there **the window vanishes at once**,
as today.

**Bounds.** A client can open and close windows as fast as it likes, so:

- All last pictures together: at most one screen's worth of pixels, and at most 4 (E). A window past
  either goes at once. (Counted with the little that comes into view at the screen's edges as they
  shrink, so that a maximized window always fits.)
- Each counts for a quarter of a second, even if it is dropped sooner, as the menus' do. So opening and
  closing fast gains nothing.
- Pictures of windows that enter: at most 4 and two screens' worth (E). One past that is drawn at rest.
- A picture larger than the painter's largest is not made.

## 6. Out of the dock's icon, or in place

The coordinator's lean for the look: a window opened from the dock grows out of its icon, every other window
enters in place, and each leaves the way it came.

**What the compositor knows today (R).** It numbers the person's presses, and knows which client each went to.
As a window opens, it judges whether the last press asked for it (`docs/activation.md`): by a token, or because
the program was started for that press. So it can tell that a window comes from a press on the dock.

**What it does not know** is where the icon is. The place of the press is not enough: the icon's rectangle is
needed, a start from the keyboard has no place, and the icon may have moved by the time the window closes.

**So the dock says it**, through a small protocol of ours, open to the shell alone:

- For each icon, a number and its rectangle in the dock's surface, told again when it changes.
- With a start, the number of the icon that was pressed.
- The same rectangles serve minimizing, when it comes.

| Case | Where it comes from, or goes |
| --- | --- |
| Opened by a press on an icon, and that press still counts when the first picture is there | The icon |
| The person pressed something else meanwhile, or the start took more than 10 s | In place |
| It is not known yet who started the program | In place. The first picture does not wait for the answer |
| From the launcher, a menu, another app, or by itself | In place |
| It closes, and came out of an icon that is still there | Back to the icon, where it is now |
| It closes, and its icon has gone or the dock is hidden | In place |

**The window passes behind the dock**, which is a layer above all windows. Its first frame is then small and
partly covered. The content is there from the first frame, but it can be read later than in place: with the
standard spring, a window is halfway to its size after 67 ms. That is a cost of this look, for the owner to know.

**Until the dock is there and says it, every window enters in place.** Nothing else depends on it.

## 7. The keyboard, the pointer and a press

Nothing changes here, on purpose. The animation is a matter of drawing alone.

- **A window that enters** has the keyboard and takes presses from its first picture. They are judged by its
  place at rest. In the first frames it is drawn somewhat beside that place, and much smaller when it comes
  out of an icon. A press where it is about to be reaches it.
- **A window that leaves** is gone for the keyboard and the pointer as it goes. What was under it is under
  the pointer at once.
- **A second press on the same place** therefore reaches what is behind a window that can still be seen: a
  double click on the close button, for one. That is so today, but the window will still be in view. Worth
  a rule of its own if it is felt in use: the second press of a double click goes nowhere if the first
  closed a window (E).

## 8. The tilt, on each painter

A turn about a horizontal axis with perspective keeps every row of the window horizontal. Rows only get
narrower and closer together.

**OpenGL ES: one more texture program**, made and used as the one that cuts round corners is (`RoundDraw`,
`src/render.rs`).

- A rectangle around the turned window is drawn. Each pixel works out which pixel of the window's picture
  it shows. The left, right and bottom edges are softened over one pixel.
- Smithay needs no change. Its own vertex step cannot do perspective, but it does not have to (R).

**pixman: strips.** The picture is turned into another of our own, 4 rows at a time, each strip scaled by
its own amount, and that one is faded over the screen. It holds for every look in which rows stay horizontal:
the tilt, the stretch, a scale, a growth out of an icon. It does not for a turn to the side.

- pixman can draw the perspective itself, but it takes 9 to 11 times as long (M).
- A strip of 4 rows is at most 0.09 pixel from the exact place, one of 8 at most 0.21 (computed).
- The fade is a step of its own because pixman is slow at scaling and fading in one (M).
- So the same look on both painters. The framework's own software painter draws no turn today (T156);
  the compositor does not depend on that.

## 9. What it costs a frame

A window of 1200 by 800 points, tilted 6° and faded, the last step alone, medians of 41 (M). A frame at
60 Hz has 16.7 ms for everything.

| | One window, scale 1 | One, scale 2 | Three, scale 1 | Three, scale 2 |
| --- | --- | --- | --- | --- |
| pixman, arm64 | 2.2 ms | 8.6 ms | 6.6 ms | **25.9 ms** |
| pixman, x86_64 | 1.6 ms | 6.6 ms | 4.9 ms | **19.8 ms** |
| OpenGL ES drawn by the processor, arm64 | 6.5 ms | 25.6 ms | not tried | not tried |
| With a graphics card | not measured | | | |

To this comes, in each frame:

- the window's own picture, where its app drew: a copy of its pixels, 0.1 to 0.5 ms with pixman (M), and
  its shadow and corners (not measured);
- what is behind it, drawn again in the whole rectangle that moves, as when a window is dragged. The kept
  blurs of what did not change are not made again.

What follows:

- **At scale 1, software drawing has room** for one window and for three.
- **At scale 2 it has room for one, not for three.** The bound is in pixels, for all windows that move
  together: in software drawing at most 4 million (one window of 1200 by 800 at scale 2). Past it a new
  one is drawn at rest, and one that goes, goes at once (E).
- **OpenGL ES drawn by the processor is not what people get**: without a graphics card the compositor uses
  pixman. Its figures only show that the tilt adds about a tenth to a plain fade there.
- **Out of an icon** the picture is smaller than the window until it arrives, so these are the most it takes
  (E: small sizes were not timed).
- With a graphics card this is one more picture the size of the window and one more draw. Expected to be
  well within a frame (E), and to be measured on the lab's machine before it lands.

**At rest it costs nothing**: no picture, no program in use, no frame asked for.

## 10. How it was measured

- **What the compositor sees**: hosted job gh-51467648266, arm64. Lines of logging in a throwaway copy of
  the compositor; Fedora 44's packages; Electron 45.8.2; each app's own protocol log beside ours.
- **The costs**: the same job for OpenGL ES (llvmpipe, 4 processors); gh-51468727975 (arm64) and
  gh-51468775986 (x86_64) for pixman, one thread. Small programs of their own, outside the compositor: they
  say what the drawing costs, not what a whole frame does.
- One machine of each kind, one run. The scripts are not kept in the repository.

## 11. How it would be built

In this order, each a step that can land alone, after the owner has chosen the look.

1. **Leaving**: `src/leaving.rs` made to hold windows too, with a fade alone. The hook before a commit; the
   place among the windows; the bounds. This is most of the risk and needs no look.
2. **Entering**: the picture of a window that moves, its clock, a close on the way.
3. **The look**: the owner's values, the tilt on both painters, Reduce Motion.
4. **Out of the dock's icon**: the protocol, with the dock's own work (T780).
5. **An app that dies**, with a graphics card.

**Checks**, each seen to fail first:

- The film of three cases: a first show, hidden and shown again, and an Electron window that waits for
  `ready-to-show`. X11 too: it runs in the toolkits' check, not in the workflow.
- The first frame that shows a window is the same frame, by number, with the animation and without.
- A key and a press in the first frame reach the window; a press where a window leaves reaches what is behind.
- Frames held at set moments (as `hold_leaving` does for menus) against the pictures of both painters.
- A client that opens and closes 100 windows in a second stays within the bounds.
- After the end: no picture kept, no frame drawn.
- With Reduce Motion: no frame in which the window is turned or scaled.

## 12. Open

For the owner, in the round on the look:

1. **Does an entering window fade at all?** Lean: no, or from 60% up (section 4).
2. **Out of the dock's icon for what is opened there, in place for the rest?** It can be built (section 6). It
   is read a little later than in place, and its blur is not exact on the way.

For the coordinator:

3. Full screen at once, in both directions?
4. The second press of a double click that closed a window (section 7): a task of its own, or left as it is?
