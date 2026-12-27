# What a frame costs without blur

T1567. Step 1: read, count, rank. Step 2: the first cut, built and off by a switch (below). The
counts and "why the card does none of it" are step 1's, taken before the cut.

**The counts are of test windows, and they say nothing of a card's time.** The times that a runner
with no graphics card takes to draw are not to be quoted as anything.

**In short.** For opaque windows the compositor already draws little more than what changed: between
1.00 and 1.15 times as many pixels in every scene counted. A window with our material costs up to 1.5
times, while it moves. What is left to save is composing that
could be skipped altogether: a video, or an app over the whole screen, shown by the card from the
app's own picture. Neither happens today, for reasons that are ours to remove.

## How it is counted

`{"cmd":"frame_cost","mode":"pixels"}` on the control socket counts each pass from its list of
elements, so it needs no card. `"mode":"times"` times our own steps on the processor instead. The two
are never on together, so the counting is in none of the times. `"off"` (the start) costs nothing.

    python3 -I test/frame-cost.py                  # headless, every scene, two sizes
    python3 -I test/frame-cost.py --read SECONDS   # in the running session

Headless, the scene `two-screens` (T985) adds a 5120x2880 screen at 2 beside one of 2560x1600 at 2,
with a moving window on each, and reads each screen by itself. On a hosted runner each screen's
frames changed 0.26 million pixels and wrote 0.27: nothing of one screen is drawn on the other.

It says how much is drawn and where our processor time goes. Frames, late frames and the longest gap
on a real machine are the OS's script: `lab/smooth.sh -n NAME --levers none --loads none`.

The counts are of the screen's pixels. They do not count what an app's picture costs to copy to the
card when the app draws into ordinary memory. The times of the card's work are T1563's.

## The scenes

The windows are a test program's, with our rounded corners, over the wallpaper, with a bar and a
dock. Millions of pixels a frame: **changed** is the screen area that differs, **written** what is
drawn (a pixel drawn twice counts twice). The buffers are two frames old.

| Scene | 2560x1600 at 2: changed, written | 5120x2880 at 2: changed, written |
| --- | --- | --- |
| At rest, something small moving in a window | 0.001, 0.001 | 0.001, 0.001 |
| A window dragged over two others | 1.448, 1.668 | 4.378, 4.702 |
| A list scrolled in a large window | 2.304, 2.368 | 8.294, 8.312 |
| A video in a window, a window over part of it | 1.819, 1.924 | 2.074, 2.240 |
| Over the whole screen, something small moving | 0.001, 0.001 | 0.001, 0.001 |
| A video over the whole screen | 4.096, 4.097 | 14.746, 14.747 |
| Our material round an opaque middle: the content changed | 1.604, 1.620 | 6.941, 6.944 |
| Our material round an opaque middle: the window dragged | 1.189, 1.797 | 3.995, 5.157 |

The desktop's end edge (T1731, `src/edge.rs`), moved in by 392 points and back, over the same windows as
the scrolled list, which are still then. A frame draws what lies between two places of the edge, in one
pass, and no window draws anything:

| Scene | 2560x1600 at 2: changed, written, the most in one frame | 5120x2880 at 2 |
| --- | --- | --- |
| The edge going in and back | 0.073, 0.150, 0.745 | 0.134, 0.269, 1.271 |
| A list scrolled, for comparison | 2.304, 2.368, 2.368 | 8.294, 8.312, 8.312 |

The most is where the edge is fastest, with the desktop, the black and the column each written there. A
frame that comes late draws more at once, since the edge has gone further: in one reading of three at
2560x1600 the most was 1.315.

## The material: whose pixels are whose

The last two scenes have a window of the test program's with our material all round an opaque
middle, over another window. The blur is on, and its picture is kept from frame to frame, as in a
session.

- **The blur's** (T1563 reads these): making its picture, which happens off screen and is not in
  these counts, and drawing that picture, counted as `material`: 0.449 million pixels a frame in the
  drag at 2560x1600, 0.884 at 5120x2880, and none when only the content changes.
- **The base frame's**: everything else.
- What lies under the material is not drawn into the screen: the kept picture is opaque. It is drawn
  off screen when the picture is made.
- Dragged, the material's ring is written twice, the blur's picture and then the window's own
  translucent pixels: with the shadow, 0.609 million pixels a frame at 2560x1600 and 1.163 at 5K.
- When the content changes, the ring is not drawn again, and no blur was made while counted.

At 5120x2880 and 1.5, with the list scrolled:

| Way | Passes | Written a frame |
| --- | --- | --- |
| exact (the default) | one | 8.303 |
| shrink | a picture at 2, then the screen | 14.757 + 8.305 = 23.06 |

## What is already right

- Nothing under an opaque window is drawn. In the scrolled scene at 5K the wallpaper has 8.286
  million pixels left out, and 0.008 drawn (at the window's corners and under its shadow).
- A small change stays small: 16 by 16 pixels changed are drawn as that.
- Rounded corners cost 0.02 million pixels a frame at most.
- What is drawn twice is what has to be blended: the shadow over what is behind it, a translucent
  bar. It is 0.22 and 0.32 million in the drag, under 0.11 and 0.17 in the other scenes.
- The shadow is already a picture made once, placed as eight slices (where the painter gives one).

## Why the card does none of it for us

Read from the code and from the display library at the version we build with. Not tried on a card:
no check has a screen with planes.

**A window over the whole screen** can be shown straight from the app's picture only if all of
these hold. Today the first two do not.

1. The app is told which formats and layouts the screen itself takes, so that it can make such a
   picture. We send no such advice for a surface.
2. Nothing else has to be drawn into the screen's picture. The pointer is, on a card with no plane
   for it, or whose pointer plane refuses it.
3. The app's picture is in the card's memory, not ordinary memory.
4. Its format is the one the screen's picture has.

Rounded corners and the windows' own decorations are not in the way: a full-screen window has none.

**A video in a window** is never put on a plane of its own: we mark no surface as a candidate, and
the library tries a spare plane only for those marked. With the mark it would still need a picture
in the card's memory, a layout the plane takes, and nothing drawn over it that the plane would hide.
A window with rounded corners is drawn by us to cut them, so a video that fills such a window to
its edges cannot go to a plane as it is.

**A card with two planes, one below the other, and no pointer plane** is a case to plan for. There
each movement of the pointer makes a frame of ours, and the pointer is drawn into the screen's
picture. The upper plane could go to one of two things at a time:

- The pointer. The library takes our pointer, which is ordinary memory, for a pointer plane only. So
  this needs a change in the library, or a pointer of ours kept in the card's memory. Then a full
  screen app's picture could be on the lower plane while the pointer moves.
- A video with nothing over it, when the pointer is hidden or elsewhere. This needs the mark above.

**The layout of our own pictures.** The library chooses it from what both the renderer and the
screen take. A compressed one is used only if both name it. `frame_cost` says under `screen` what
was shared, what only one side has and how many planes there are, and names the layout drawn into.
The log now warns once, at screen set-up, when only the plain layout is shared. No check reaches
either: they need a real screen.

## Cut 1, built: an app over the whole screen shown from its own picture

Off unless `ROUGE_COMPOSITOR_SCANOUT` is set. It stays off:

1. until the compositor waits for an app's picture to be finished (T1573). Nothing waits today:
   shown directly, an unfinished picture waits in the kernel's commit and holds the whole screen, or
   with some drivers is shown unfinished;
2. until the code has had its outside readings.

Seen on a virtual card (`test/scanout-check.py`, the workflow `desktop`'s job `scanout`), on no real
one. It is one screen's: the advice, the window that has it and how often the screen was set up
move to each screen's own when there are two.

**The app is told** what the screen takes, when its window is in front and fullscreen, in 8 bits a
color only. It keeps that advice while something lies over it, so a passing thing makes it remake
nothing. Another app's window that nobody asked for opens under it and changes nothing.

**The library shows an app's picture only if it knows the device that made it.** An app need not
say (only linux-dmabuf version 6 can), so we say ours once our renderer has taken the picture. Read
in the library at our pin (`backend/drm/exporter/gbm.rs`, `can_add_framebuffer`, and
`wayland/dmabuf/dispatch.rs`, `SetSamplingDevice`), and seen: without it, never shown.

**What may be shown as it is** is what would look as our own drawing of it: 8 bits a color, as our
buffers have. A float, wide-color or 10-bit picture is always composed (colors: T531). Only the
screen's own plane takes an app's picture.

**The app's way is open for one window alone:** the one that has the advice, while it is the front
fullscreen one. Every other picture is composed.

**The card is not asked about every picture.** The library's test is skipped when the new picture
equals the shown one in format, layout, crop, place, turn and opacity, whatever else differs. The
kernel checks every commit in full all the same, so what it would refuse is refused there.

**A commit refused:** composed at once, and that window is composed from then on, for as long as it
lives or until the screen is set up anew. Counted (`refused_pictures` in `frame_cost`). The refused
frame's presentation answer is "discarded" although the composed frame then shows that picture.

**After a frame that was not composed.** Read in the code, not checked unless said:

- The app gets its buffer back when the next frame has replaced it on the screen.
- `pace.rs` is told nothing: our drawing took no time. It goes on from the composed frames.
- Frame callbacks and the presentation answer go as for any frame. No app is told its picture was
  shown as it is ("zero-copy"): it would learn from that when something came over its window.
- A screenshot or a check's `picture` composes from the list of elements, as ever.
- The first composed frame draws what the buffer's age says it lacks. No picture compared.

**What lies over the window** is composed from its first frame on: a notification, a menu, a second
window of the app's, the lock's cover (all checked). Not tried: the volume overlay, a popup that is
leaving, the desktop's rounded corners, the pointer.

**What no check sees:** which formats and layouts a real card takes, tearing or a stall when changing
between the two ways, frame times, a pointer, more than one screen.

## What is done again each frame though nothing changed

From reading the code. The whole list of what to draw is built again: every window's surfaces
walked, the frames' and corners' elements made, the blur's preparation called. After the frame,
every surface is walked again (which screen it is on, its timing answer). On a runner that draws in
software, building the list, the damage search and what follows the frame each take tens of
microseconds with three windows.

## What to cut, in the order of what it saves

| | Cut | Saves | Risk | How it would be checked |
| --- | --- | --- | --- | --- |
| 1 | An app over the whole screen shown from its own picture | counted: all composing of that frame, 14.7 million pixels written and as many read at 5K, 4.1 at 2560x1600 | a picture the screen refuses, found only at the commit; tearing or a stall when changing between the two ways (a guess) | on each card: `frame_cost` says where the element went; late frames by `lab/smooth.sh` |
| 2 | With 1, where there is no pointer plane: the upper plane for the pointer | without it, 1 does not happen while the pointer shows | a change in the library we would carry | the same; the pointer's picture against a composed one |
| 3 | A compressed layout for our pictures, where only the plain one is shared | guess: memory traffic of every frame, none of the pixel counts | a layout the screen shows wrong | the log's warning, then the card's timer before and after |
| 4 | Keep the exact way where the shrink way is not clearly better to look at | counted: 14.8 million pixels a whole-screen change at 5K and 1.5; computed from its size: a 105 MB picture | the look between whole scales | the two ways side by side on a real panel |
| 5 | A video in a window on a plane of its own | counted: the video's area, 2.1 million at 5K (1.8 at 2560x1600) | what lies over it vanishes under a wrong order; a change of way each time a menu crosses it | as 1, with a menu moved over the video |
| 6 | The material's ring drawn once, the blur's picture and the window's pixels together | at most the material's own pixels: 0.9 million at 5K in a drag, none when content changes (counted); what it saves of the time is a guess | a drawing program of our own for windows over a material | the counts of the two material scenes, and pictures compared |
| 7 | The list of what to draw kept while nothing changed | guess: under 0.1 ms of processor time a frame | a change missed is a stale screen | the processor steps of `frame_cost`, and the whole desktop check |
| 8 | With several screens: each window's reach kept, and marked stale by what changes it, in place of being found at each pass | measured: about half of 3 us a pass for each window on another screen | a missed mark is a window that is not drawn: a commit, a move, a resize, a mode, a popup, a picture that fades and a screen's change each need one | the `screens_pace` step, and a long random run of changes |
| 9 | With several screens: the library's `Space::refresh` only when a window or a screen changed | measured: about two fifths of the same 3 us | an app not told that its window came to a screen or left it; or a change in the library we would carry | the outputs each surface is told of, in the `screens` steps |

Rows 8 and 9 are the two costs that a window on another screen still has (T985, step 2, part D; not
cut for now). The time of a pass with 60 such windows was 390 us on the CPU painter and 634 on the
card's in software before part D, and is 261 and 463 us, against 89 and 256 with none (a hosted arm64
runner; all the figures are in [several-screens.md](several-screens.md)). The shares are of each
step's time on another such runner. A window's reach is found once a pass where the pass's callbacks
and its frames go out together, and twice where the callbacks went at the refresh before it, since
windows can move in between.

Nothing in the drawing of the scene itself comes near the first four.

Not worth cutting: the shadow while dragging (0.29 million pixels at 5K, 6% of what is written,
and the look would change) and the rounded corners.

A video in a window can only go to a plane, and an app's picture to the screen, if the app draws
into the card's memory. Apps that draw into ordinary memory are copied to the card each time, which
none of the cuts above removes.

## A few passes that take several times as long (T1582)

On a real machine a few passes, at even distances, took several times as long as the others. The
time was inside the graphics library, on whichever call of ours came next, and not in our code. It
comes where a pass hands its work to the card, after a set number of such hand-overs, whatever else
the pass does: more draws or more settings change nothing.

Some of the hand-overs were ours. The blur told the card at each step of its filter that the old
pixels of the step's picture did not matter, and that call is handed over on its own. A clear of the
whole picture says the same to a card that draws in tiles, and is not. The filter clears now, and
the pictures are the same to the byte.

The rest were the library's painter's: fences and waits round every picture drawn or written, about
two for each draw, shadow slices the largest share. They grew with every window and every blur.
The renderer is made without them now (T1729; the rule and the counts are in the
[README](../../README.md#drawing-without-the-librarys-fences)), and what is left is one hand-over a
pass and one for each blur's picture made again. What a driver hands over by itself is not in any
of these counts.

The software painter pays a little for the clear, since it has to write the pixels. Only our own
checks use it: a session with no card draws with the processor's painter, which this does not touch.

## Two blurred windows of different sizes (T1587)

A blur is made in steps, each into a working picture. The compositor kept one set of those, for the
next blur that read the same size. With two blurred windows of different sizes, each blur threw the
other's set away and made its own. It was point 3 of T608.

Counted with every blur made in every frame (`test/blur-trial.py --sizes`), the working pictures made
a frame by the card's painter, before the change:

| Windows | Working pictures made a frame |
| --- | --- |
| Two that read the same size | 0 |
| Two that read different sizes | 14 |
| Three that read different sizes | 21 |
| Two of one size, the set thrown away between them (a control) | 14 |

The processor's painter made 0, 2, 3 and 2. On one of the two real machines the making was a cost
that showed, and it was the control's too, so it was the making and nothing else about two sizes. On
the other it did not show.

Now there is one set a size in place of one for all:

- A set goes, before the pass's blurs, once no material reads its size: a resized window leaves
  none behind. While a window is moved, the sizes a grid's step away are kept too, since what its
  blur reads changes by that as it goes.
- The sets hold at most two screens' worth of bytes, a screen being 4 bytes a pixel: 33 MB at
  2560x1600, 118 MB at 5120x2880. Past that, the set used longest ago goes first. One set of a blur
  that reads the whole screen is 22 MB and 79 MB (the card's painter at 2).
- With no blur for half a second (`REST`), all but the last used are given back. A still desktop
  holds one set, as before.

The steady counts are now 0 and 0, on both painters, and what is seen is the same to the byte. The
check is the `materials` step's lines marked `(sizes)`.

A set cut down from one larger one was not taken: the filter would read other pixels at a region's
edge, and the pictures would differ.

## Several blurred windows share their steps (T1590)

A blur's time is many small steps, each with a picture of its own to write. The card changes what it
writes to at every step of every window. Where several blurs are made in one pass, they can change it
once a step for all of them: what each reads is drawn into its own part of one larger picture, and
the filter's steps run over every part before the next picture is bound.

The rule, on the card's painter only:

- A blur waits for the others unless it reads the box of one that waits. Then those are written
  first and it begins the next group, so a window over another still sees it blurred.
- A group of one is drawn as a blur was before.
- Each tap is held within its own part by the shader. The pictures are the same to the byte as with
  each blur on its own.
- The shared picture counts in the same limit as the sets of working pictures, two screens' worth of
  bytes a screen: 118 MB at 5120x2880, and 33 MB beside it for a screen of 2560x1600, so 151 MB at
  the most for the two. A group that does not fit is drawn each on its own.
- Its sides are whole numbers of 256 pixels. It is kept while the parts fit, so a window being
  resized makes none at each size, and is made smaller once it has had over twice the room for half a
  second.
- With no blur for half a second it is given back. A still desktop holds no more than it did: one set
  of working pictures at the most.
- If it cannot be made or drawn, each blur is drawn on its own in the same pass, the log says so
  once, the control socket's `material` says `sharing_off`, and there is no sharing until the
  working pictures are next freed.

The other way tried, a border of what lies beyond round each part with nothing to hold a tap, was
not taken: at the screen's edges its picture differed, and it was not the faster one.

The check is the `material_shared` step. `test/blur-trial.py --sizes --alone` reads the same scenes
with every blur on its own.

The speed trial's strips (`test/pack`, `--sharing`) are not the same at its two screen sizes, so
its two sizes are not to be compared: each strip is 300x560 pixels at 2560x1600 and 800x1120 at
5120x2880, and each blur reads about 704x896 against 1216x1536.

## A 5K screen with windows drawn on the card (T1803)

The speed trial (`test/pack`, T1753) was read on two real machines. Its windows draw on the card, as
apps do, and redraw all of themselves in every picture: the hard case. The figures are not given
here.

One machine stays well within a picture's time in every scene. The other does at 2560x1600, or
nearly, and not at 5120x2880 once three windows lie over each other, or a blur is among them.

**Where the time goes on that one**, as far as these readings can say:

- Little of it is the compositor's own processor time. Most is the card working on our picture.
- The card's time goes roughly with the number of pixels.
- Each further window adds to it. The trial's windows do not say what of them is opaque, so each is
  blended over all that lies under it, seen or not.
- A blur adds to it, and adds more the more windows lie under it: what is behind the blurred strip
  is drawn a second time, into the blur's own picture, before the filter runs.
- Waiting for the apps' own drawing on the same card is a small part at the middle. This is rough: it
  is the time to the card's fence less the other two, which come from separate runs. The card's timer
  may also count time in which the card worked on an app.

**Real windows are not the trial's.** The compositor already leaves out what a window covers, in the
picture and in the blur's, where the window says that it is opaque. Our framework's windows say so
(`kit/patches/rune/host-opaque-region.patch`, `kit/crates/backend-rune/src/material.rs`); the
trial's do not. No reading of our own windows has been taken at this size, so what the desktop
really costs there is not known.

**Where it stands.** The everyday scene meets the target in the middle on both machines; the
slowest one in a hundred does not yet, and that is looked at first. Cut 1 waits for it. It is still
the first cut for the scenes in which everything moves, and a check of pictures in movement is a
condition of it: they have been compared only still.

The speed at which a graphics card runs is a power setting of the system. When the card finishes a
picture can depend on it, and the compositor leaves it as it is.

**What to do, in the order of what it is likely to save.** Every saving but the first's direction is
a guess until the reading below.

| | Cut | Saves | Risk | How it would be checked |
| --- | --- | --- | --- | --- |
| 0 | Not a cut: the trial's windows made as ours are (opaque content, glass at the side) | nothing; it says how much of the miss is the trial's own making, most likely much of what the covered windows cost | none | the same scenes, both kinds, by turns |
| 1 | What is behind a blur drawn at half size at once, in place of at full size and then halved | a guess: the largest step's writes and one reading of them, for each blur | the pictures are not the same to the byte; thin lines behind glass could shimmer as they move | each step's time with the card's timer before and after; still and moving pictures side by side |
| 2 | A compressed layout for our own pictures, where only the plain one is shared (row 3 above) | a guess: memory traffic of every picture | a layout that the screen shows wrong | what `frame_cost` says is shared, on the machine |
| 3 | The material's ring drawn once, the blur's picture and the window's pixels together (row 6 above) | little: the material's own pixels | a drawing program of our own | pixels counted, pictures compared |

Drawing less because little changed is no cut here: the hard case changes every pixel of its windows
in every picture, and a desktop at rest draws nothing already.

**The reading needed next**, one pack for the slower machine: the scenes at 5120x2880 with windows
as ours are and as the trial's are now, and for the blurred ones each step's time (`card_times`,
`steps`). Only that says whether cut 1 is worth its change of look.

### Windows as ours, cascaded: which strips are blurred

Counted on a runner, three and six windows as ours, each with its glass strip, on the compositor's
own `material` count.

- **No strip is hidden.** Each window stands 32 points down and right of the one below. A strip
  shows 64 pixels of itself bare, and the rest of it through the glass strips above. A blur is left
  out only where one opaque rectangle covers all of it with no blur between reading it, and none of
  these is so covered.
- **All windows drawing:** one blur fewer than there are windows, a picture. The lowest has nothing
  behind it that changes, and keeps its picture.
- **Only the front window drawing:** no strip is blurred at all. What a window draws is in front of
  its own glass. The dock, where there is one, is blurred once a picture.
- **None shares its steps.** Each reads the strip below it, so each begins a group of its own.
  Sharing gives nothing to cascaded windows.

**The step timers where steps are shared.** A timer is opened and closed round each draw. Shared
steps draw several parts into one picture one after another, and a timer's end between them likely
makes a card that draws in tiles end its pass over the whole shared picture each time (a guess, from
step times that add up to far more than the same work untimed). Nothing is to be concluded from the
steps where blurs are shared. A timer round all the draws into one picture, in place of each, would
end no pass that would not end anyway; not built.

### Cut 1 as a plan: what is behind a blur drawn at half size at once

No code until the reading above is in.

**What changes.** Today what is behind a blur is drawn at full size into the first picture of its
chain, and the filter's first step halves it. The cut draws it straight into the half-size picture.
The first picture and the first halving go. The rest of the chain, the material's own draw and the
saturation stay as they are.

**How to draw it.** The region's full size for the drawing, on a half-size picture, with the
viewport halved. Every element then keeps its own geometry, its damage and its rounding, and the
card's sampling does the halving. Read in Smithay at our pin and tried on a runner in the trial
(not to land): a frame sets its viewport once, when it starts, so it is set again after each small
picture made within an element's draw; the corner and material programs read the viewport for their
`to_px`, and follow it by themselves; and the damage tracker stays, the first element drawn setting
the viewport and clearing, since the tracker's clear is made at full size. Still pictures of one
scene at scales 1 and 2, both ways, differ by 4 of 255 at most, in about 3% of their values.
Movement is not looked at, and the cut does not land before it is.

The other way, wrapping each element to halve its geometry, is not proposed: it rounds each piece by
itself, so that pieces which meet can open a seam, and the corner cut works from whole pixels.

**Every kind of element it touches.** What is behind a blur can be any of them.

| Element | What the half size does to it |
| --- | --- |
| `Surface`, `Crop`, `Beside`, `Leaving`, `Full` (the wallpaper and the whole-pass pictures) | sampled at half size: where the source is one pixel to a screen pixel, each new pixel is the average of four |
| `Memory`, `Snapped` (cursor, painter, title bars, shadows) | the same; the shadows are soft already |
| `Solid`, `SnappedSolid`, `Black` | nothing: flat color |
| `Rounded`, `RoundedLayer` | the corner program finds its place from `gl_FragCoord`: its `to_px` is made from the viewport |
| `Material` (a blurred window under another) | the same, in the material's program; its picture is sampled as before |
| `Fill` | sampled; its program does not use `gl_FragCoord` |

A straight edge at an odd pixel becomes one mixed pixel, which is what the filter's first step makes
of it today. A corner's one pixel of smoothing becomes half a pixel of the small picture, or is
widened to one: judged by the pictures.

**Where it does not apply.** A region with an odd side (cut off by an output of odd size) is drawn
as today: the half-size picture would average the clear color into its last row. The same where the
chain has one halving only. The processor's painter (pixman) shrinks by its own way and is not
touched, nor is `draw_onto` for a popup that leaves.

**Shared steps.** The shared picture's first level goes too: parts are placed on a grid of half the
size. Blurs shared and alone must still give the same bytes (`material_shared`).

**What changes in the pictures.** Not the same to the byte. Today's first step takes five taps, a
little wider than an average of four. After five more halvings and a deviation of 60 pixels the
difference in a still picture should be too small to see. The risk is movement: fine lines or text
moving behind glass could make it shimmer. Both are guesses.

**How it is judged.**

- A test word that draws full size again, so that one compositor gives both pictures.
- Still pictures of the same scene, both ways: the largest and the mean difference of a channel, on
  a busy background, text, one-pixel lines and rounded windows over one another.
- Lines of one pixel moved one pixel at a time behind a blur: how much a fixed pixel of the blurred
  picture varies from frame to frame, both ways. The cut must not raise it visibly.
- The `materials`, `blur_look` and `material_shared` steps pass, and no tolerance is widened for it.
- The owner sees both, side by side, before it is kept.
- On a real card, `card_times`' steps before and after.

**What it saves, in pixels, for one blur with one window behind it.** Today the drawing and the
first halving write 1.25 times the region and read the region 1.25 times over. The cut writes a
quarter of the region. Each further window behind saves three quarters of the region more, in the
drawing and in its sampling. The rest of the chain writes under half of the region, as before.

| Blur, and the screen | Region read | Pixels no longer written | No longer read by the halving |
| --- | --- | --- | --- |
| The dock, 2560x1600 | 0.64 million | 0.64 million | 0.80 million |
| The dock, 5120x2880 | 1.13 million | 1.13 million | 1.41 million |
| A sidebar the window's height, 2560x1600 | 1.43 million | 1.43 million | 1.79 million |
| A sidebar the window's height, 5120x2880 | 2.58 million | 2.58 million | 3.23 million |

A blurred window over N windows saves, more exactly, the region times (0.75 N + 0.25) in writes.
What this is worth in time the pixels do not say: a card that draws in tiles, small steps and its
clock all come between.

