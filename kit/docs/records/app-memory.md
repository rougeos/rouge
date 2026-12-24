# Where an app's memory goes

Measured on 2026-12-23 (T421): two apps and one piece of the desktop, first by kind of memory, then
by who holds it, then the cuts this shows, with what each saves and costs.

**In short.** A heavy app (Tasks) holds about 110 MB of its own. More than half of that is JavaScript
memory, and most of the JavaScript memory is empty: V8 holds 55 MB for objects that take 18. One
collection once the app is at rest gives 41 to 43 MB back. An ordinary app (Files) holds 45 MB. A piece
of the desktop holds 78 to 100 MB on a machine with no graphics card, most of it for the software GPU.

- **Its own** is the memory only this program holds: what one more copy of it costs.
- **With its share** adds its part of what programs share: Node, the native module, the graphics
  drivers, the other libraries. Those are files, in memory once for the machine. Each program was
  measured as the only one of ours running, so it carries nearly all of them here.

Every figure is in MB, the median of three starts, read 6 s after the first frame with nothing going
on, on GitHub's runners (4 processors, no graphics card). Every program has the C library held to two
pools (`MALLOC_ARENA_MAX=2`, T522) unless a line says otherwise.

## By kind of memory

The image's own build (1.20261223.3842): its Node, launcher, native module and apps, taken out of the
published dev image. Its own, and with its share in brackets.

On arm64:

| | Tasks | Files | Menu bar |
| --- | --- | --- | --- |
| JavaScript (V8) and other large blocks | 67.7 | 23.4 | 20.2 |
| The C library's pools | 38.7 | 16.4 | 74.9 |
| Graphics drivers | 1.7 (22.6) | 1.7 (22.6) | 1.7 (49.4) |
| Node's program | 0.9 (42.8) | 0.9 (37.5) | 0.9 (36.5) |
| Our native module | 0.9 (27.9) | 0.9 (27.5) | 0.9 (28.6) |
| Other libraries, ICU included | 1.1 (23.1) | 1.1 (24.4) | 1.1 (22.4) |
| The window's pictures | 0.0 (2.7) | 2.7 (4.0) | 0.6 (2.0) |
| **In all** | **111.8 (226.2)** | **46.1 (154.8)** | **99.7 (233.8)** |

On x86_64:

| | Tasks | Files | Menu bar |
| --- | --- | --- | --- |
| JavaScript (V8) and other large blocks | 67.7 | 23.3 | 20.7 |
| The C library's pools | 35.1 | 13.8 | 51.2 |
| Graphics drivers | 1.5 (20.7) | 1.5 (20.7) | 1.5 (51.3) |
| Node's program | 1.0 (44.0) | 1.0 (38.2) | 1.0 (37.0) |
| Our native module | 1.2 (31.5) | 1.2 (31.2) | 1.2 (32.0) |
| Other libraries, ICU included | 1.2 (23.8) | 1.2 (25.1) | 1.2 (23.2) |
| The window's pictures | 0.0 (2.7) | 2.7 (4.0) | 0.6 (2.0) |
| **In all** | **107.8 (225.7)** | **44.8 (156.4)** | **77.6 (217.8)** |

Each cut below, tried on the same image. Its own memory, in all:

| | Tasks, arm64 | Tasks, x86_64 | Files, arm64 | Files, x86_64 | Menu bar, arm64 | Menu bar, x86_64 |
| --- | --- | --- | --- | --- | --- | --- |
| The pools not limited, as shipped | 123.5 | 110.5 | two already | two already | 109.9 | 78.1 |
| Two pools | 111.8 | 107.8 | 46.1 | 44.8 | 99.7 | 77.6 |
| and V8's space for new objects held to 4 MB | 87.3 | 83.8 | 46.1 | 44.6 | 99.8 | 77.6 |
| two pools and one collection at rest | 68.7 | 66.4 | 41.9 | 40.6 | 97.6 | 74.7 |
| all three | not tried | 65.5 | not tried | 40.6 | not tried | 75.2 |

The menu bar takes 22 MB more on arm64 because the C library asks for its pools in pieces of 2 MB
there, so the software GPU's scattered blocks keep more of them.

## Who holds it

Read with a sampler that keeps the call stacks of the memory still held. It needs the native module's
symbols, which the shipped one does not have, so this is the workflow's build of the same day and not
the image's. The totals differ by a few MB. arm64, its own.

| | Tasks | The desktop's program |
| --- | --- | --- |
| The software GPU | 0.6 | 63.1 |
| V8, the space for new objects | 33.4 | 4.7 |
| V8, objects kept | 26.4 | 11.8 |
| V8, compiled code | 1.4 | 1.0 |
| SQLite | 11.4 | 0.0 |
| Freed, and kept by the C library | 7.7 | 7.8 |
| Our tree and elements | 8.0 | 0.1 |
| The renderer's tree and elements | 6.1 | 0.2 |
| Node's own | 5.0 | 4.8 |
| Fonts, text and glyphs | 4.1 | 2.5 |
| ICU | 1.1 | 1.1 |
| The window and the display's protocol | 0.4 | 0.5 |
| Not told | 1.8 | 1.6 |

What the lines mean:

- **V8's two spaces are mostly empty.** In Tasks the space for new objects holds 33 MB with 6 in use.
  It grows while the app starts and V8 gives it back only at a collection, which an app at rest never
  asks for. The kept objects hold 19 MB with 8 in use, for the same reason. The rest of that line is
  V8's large objects and the launcher's own JavaScript, about 5 MB in every program.
- **SQLite in Tasks is the app's data.** The app keeps the whole board, 11 MB of text, in a database in
  memory.
- **Our tree** is a table of 748 elements in 1,024 places of 3,464 bytes (T581), and their text and styles.
- **The accessibility bridge** is too small to appear: under 0.1 MB with no screen reader running.
- **The tables of translated text** are JavaScript objects, so they are inside V8's kept objects. This
  reading does not tell them apart.
- **An app takes almost nothing from the software GPU**, because it draws on the processor. It still
  loads the drivers to look for a card; T420 stops that where there is none, which saves about 30 MB
  once for the machine and 3 to 4 MB in each app.
- **A piece of the desktop draws through the GPU only**, so with no card it takes the software one
  whole.

## The cuts, by what they save

| | Saves, of its own | Costs | Proposed |
| --- | --- | --- | --- |
| **One collection when an app has been at rest for a while**, with its window open | Tasks 41 to 43, Files 4, menu bar 2 to 3 | the app's JavaScript stops once for 9 to 19 ms (27 in the canvas, 54 at worst), while drawing goes on; the first change after it takes 2 ms more at the median, and one in ten 5 ms more or longer | build it first |
| **The desktop's surfaces drawn on the processor where there is no card** | about 60 in the desktop's program | 500 to 700 lines in the renderer, to keep at each rebase | leave: it helps only where there is no card, which is mostly virtual machines |
| **V8's space for new objects held to 4 MB** | Tasks 22 to 25, the others nothing; with a collection at rest, 1 more in Tasks | every change of screen takes 4 to 5% longer | leave: the collection gives more back, and its cost comes once after a rest and not at every change |
| **Two pools for the C library** (T522) | on arm64 Tasks 12, menu bar 10, Messages 39; on x86_64 3 or less (Messages from T522) | none found (T522) | being landed |
| **The Tasks app's database on disk** | up to 11 in Tasks | reads from disk at the start and in lists, not measured | the app's own choice |
| **The tree's table in smaller steps** (T581) | about 1 in Tasks; half the table in an app whose table has just grown | see T581 | being landed |
| **The interface's font held once** | about 1.2 in each app | a change in the renderer, which brings its own copy | leave until the renderer is next changed there |
| **Freed memory given back at rest** (`malloc_trim`) | 1.3 in Tasks, 0.8 in the demo | a call at rest | leave: the 8 MB are scattered in pages still in use |

No cut made the first frame later. With the 4 MB space Tasks showed it sooner, 289 against 305 ms on
arm64 and 302 against 328 on x86_64; the arms were not taken in turn there, so that is a hint only.

**Why the collection comes first.** It gives back the most, and the code exists: an app kept without a
window already asks for one as its window closes (T541, `packages/react/src/release.ts`). What is new is
when. With a window open:

- The app must have been at rest for some time, so that few presses meet the pause or the slower change
  after it. How long is to be chosen with a trial; half a minute is a start.
- It runs once, and not again until the app has worked since.

**How the costs were read.** The canvas switched between all its screens, 171 switches a round, eight
rounds with each setting and eight without, taken in turn on the same runner (arm64, two pools). How
much longer a switch took, from the press to the frame:

| | At the median | One switch in ten, at least | All switches together | The screen that lost most |
| --- | --- | --- | --- | --- |
| New objects held to 4 MB | 0.4 to 0.6 ms | 4.2 ms | 4 to 5% | 26 to 38 ms |
| New objects held to 2 MB | 0.8 to 1.0 ms | 6.2 ms | 6 to 7% | 70 to 82 ms |
| A collection before every switch | 2.2 to 2.3 ms | 5.5 ms | 12% | 59 to 75 ms |
| Nothing changed, against itself | 0.15 ms | 1.2 ms | | |

The third line is the price of the first change after a rest, paid here at every switch on purpose.
Held to 2 MB, Tasks is 3 MB smaller than at 4 MB.

## Measuring it again

`kit/tests/bench/memory.py`, in the session of the checks. Its head says how to read the image's build
(`--node`, `--cli`, `--installed`) and how to ask who holds what (`--heap`).

The runs behind this page: the image on arm64 (gh-51440016460) and on x86_64 (gh-51449377715), who holds
what and the smaller space (gh-51442321425), the collection's cost (gh-51450733256). The last two hold
their trials' scripts in their commands.
