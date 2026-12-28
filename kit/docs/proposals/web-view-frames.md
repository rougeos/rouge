# The way of a web page's frame on our own system (T1660)

**Status: research, 2026-12-26.** The first proof (`kit/docs/web-view.md`) now runs on Linux: on hosted
runners with frames from the processor, and on both of our real machines with frames from the card.

**(M)** measured on a hosted runner, **(P)** seen on both real machines with the reading pack, **(R)** read in source or public documentation, **(I)** inferred.

## The answer in ten lines

1. The first proof draws pages on Linux, both processor types, under our compositor (M).
2. It had a fault in code all platforms share (R): nothing woke the window for a new frame. Seen on Linux, repaired (M).
3. The card's way is wired: the engine's dmabuf goes to our renderer, sampled where it is when it can be. On both real machines every frame came that way, without a copy (P).
4. The ready-made framework takes the buffer back before we have read it: tearing is possible (R).
5. It cannot be told when our screen shows a picture. It draws on its own timer (R).
6. So 120 pictures a second in step needs our own embedding: hold the buffer until released, and pass our frame times in (I).
7. A film cannot reach a screen plane today at any of the three places. It is one more draw each in the engine, the app and the desktop (R, I).
8. On top of the engine's own share (the engine page's number), each further page adds 13 to 36 MiB small, 110 to 125 heavy (M, software).
9. The engine's library is 270 MB stripped; the arm64 one is aligned for 16 KiB pages (M).
10. At 60 pictures a second our window draws every one. At 120 it does not, whatever the size (P). Why is the next thing to find.

## 1. Linux, what was seen

Under our compositor with no screen, frames as pixels in memory, renderer on llvmpipe (M).
`kit/tests/tools/web-probe/run-linux.py check`, runs gh-51955941488 (arm64) and gh-51955964032 (x86_64):
12 of 13 on each.

| Worked | |
| --- | --- |
| Two pages, rounded and clipped, our popover above | pictures of the screen looked at |
| Click into a field, typing, hover, hand cursor, wheel, Tab | the page reported each |
| A select's list (the engine's second picture) | arrived and drawn |
| Resize | frames of the new width arrive; the last one holds meanwhile |

**Repaired: a page was painted at one pixel a point** (T1688), whatever we answered when the engine asked
for the screen's scale (M, P). The engine asked the page's window for the scale, and an off-screen page has
none. It takes ours now: the engine's feature `WaylandFractionalScaleV1` is off (`web-cef/src/main.rs`).
`web-probe scales` checks it, and would say so if a later engine dropped that name (M, through memory; a
graphics card's frames are not measured again yet).

**Repaired: the window was not woken.** Nothing called the renderer surface's `set_waker`, so a new frame
was seen only when something else drew the window. Before: 7 of about 300 frames drawn in 5 s, and a page
seconds stale on the screen. After: 286 of 296 (x86_64), 138 of 170 (arm64, where software drawing is slower) (M).

**Times on a hosted runner say nothing of a real machine** and are not repeated here.

## 2. The graphics card's way

One frame, from the engine to the screen. Steps 1 to 3 are the engine's, 4 to 7 ours, 8 and 9 the desktop's.

```
1  page's layers  --draw-->  the engine's own picture              (engine's GPU process)
2  engine's picture  --COPY 1 (draw)-->  a dmabuf from a pool of 11 (capturer)        (R, T1659)
3  engine WAITS for the card to finish, then calls us              (R, T1659)
4  present(): descriptors duplicated; no wait, no pixel touched    (backend-rune/src/surface.rs)
5  window wakes; at its next draw the dmabuf is imported (once per buffer) on the renderer's graphics queue
6a one plane, RGB, a modifier it can sample: drawn straight from it (no copy)         (R)
6b otherwise: COPY 2 into one of 3 textures of the renderer's                          (R)
7  window's picture --> the compositor, as any app's (its swapchain buffer)
8  compositor composes the screen  --DRAW-->  screen buffer
9  page flip
```

| Question | Answer | Source |
| --- | --- | --- |
| Formats | `AR24` (BGRA) or `AB24` (RGBA), premultiplied, sRGB | `web-cef/src/view.rs` |
| Modifier | whatever the engine's allocator chose; passed through, and taken by our renderer as it is (P) | pack |
| How long the planes are the engine's promise | **the callback only**; "cannot be accessed outside of this callback" | `cef_render_handler.h`, 158.0.7 |
| How long we use them | 6a: until the next frame replaces it. 6b: until the copy at our next draw | `rune-media-surface/src/native_surface/linux.rs` at our pin |
| Sync file | none given, none needed for the engine's writes (step 3). The renderer would take one | T1659; `Dmabuf::acquire_fence` |
| Imports | once a buffer: we know 16 again (pool: 11). **The renderer keeps 512 MiB of imports**, 8 buffers at 5120x2880: there, a pool of 11 taken in turn is imported again at every frame (I, from the limit) | `surface.rs`; `OPENED_BYTES`, `linux/importer.rs` |
| Ownership of the image | barriers from and to the "foreign" queue family around each use | same, `linux/importer.rs` |
| Queue | the renderer's one graphics queue | same |
| Which card | the engine must draw on the same card as our window | (I) |

**The hazard.** Both 6a and 6b read after the callback has returned, when the engine may hand the buffer to
its next frame. Its pool is 11 buffers (T1659), so the buffer we show is usually the last to be reused, and
the pack counts how soon. "Usually" is not the bar: a half-drawn page is possible (I). macOS had the same,
and saw 1 or 2 frames in 300 land on a buffer still held.

Three ways out:

| Way | Cost |
| --- | --- |
| The embedding holds the buffer until we release it | a small change to the framework's `video_consumer_osr.cc`, or ours by nature (T1659). No copy added. **Proposed** |
| We copy inside the callback, on a Vulkan device of our own | one more copy a frame, about 59 MB a frame at 5120x2880, and code thrown away later |
| A renderer call that copies and waits, on our fork | the same copy, and a wait on the drawing thread |

## 3. In step with the screen

**Today.** The engine draws on its own timer, 60 a second unless told otherwise (`ViewOptions::frame_rate`).
Its timer and the screen's have no relation, so a picture waits up to one engine period before it is made and
up to one refresh before we draw it, and at 60 on a 120 Hz screen each picture shows twice, now and then
once or three times (I).

**The ready-made framework** has an external begin frame: we call it, and it draws one frame. The call takes
no arguments; it fills in "now" and the set rate (T1659, `render_widget_host_view_osr.cc`). So we could choose
the moment, at our window's frame callback, but not say when the picture will be shown.

**Our own embedding** can pass the engine full frame times: time, deadline and interval (T1659,
`ExternalBeginFrameController`; the engine's comment says it is used for headless and one other platform, so
it is a less travelled path).

Pictures behind the pointer, at 120 Hz, a refresh being 8.3 ms. All inferred; nothing here is measured.

| | Engine's work starts | On screen after the input |
| --- | --- | --- |
| Our own controls | at once | 1 to 2 refreshes |
| A page, free running | at the engine's next tick | 2 to 4, uneven |
| A page, begun at our frame callback | at our frame | 2 to 3, even, if the engine and its wait fit one refresh |

The engine's wait for the card (step 3) is inside its refresh: a heavy page that needs more than about 8 ms
to draw and finish slips one refresh and shows 60 (I). The desktop's own 4.2 ms is after ours and is not the
engine's to use.

**A scroll by a finger.** Our wheel events carry points and the gesture's phases to the engine, which scrolls
itself. So a page follows the finger one to two refreshes behind our own lists, and its flick is Chromium's,
not ours (I). Whether 120 events a second reach the page evenly is for the trial on a machine.

**What the adapter lacks for it:** a tick from our surface to the producer (`SurfaceClient` has none). Not
built: without a card there is nothing to judge it by.

## 4. A film in a page

The aim: the film's buffers go to a plane of the screen, and nothing draws them again. Today it is drawn
three times: into the page's picture, into our window, into the screen's picture.

| Place | What stands in the way | What it would take |
| --- | --- | --- |
| Engine | off screen, the film is composed into the page's one picture; the ready-made framework hands out nothing else (R) | our own embedding, with its later output without a copy, hands the film out beside the page (below) |
| Renderer | the web view is one texture. It can host a child surface (`attach_subsurface`), but its video path samples into the window (R) | the film's dmabuf on a subsurface, below the window with a hole in it where our controls must lie over the film (I) |
| Compositor | no surface is marked for a plane, so none is tried; only a full-screen app's picture, behind a switch that is off (R, `desktop/compositor/docs/proposals/frame-cost.md`) | mark it, ask for a format the plane takes, and compose when the card says no |

**The engine's path** (T1659, read in Chromium's main on 2026-12-26, not tried). The captured picture is
always one composed picture, so this comes only with an output of our own in the engine's compositor (an
`OutputPresenter` under `SkiaOutputDeviceBufferQueue`), which is given each plane through
`ScheduleOverlayPlane`; `OverlayStrategyUnderlay` leaves a hole in the page where an opaque film lies.
Off screen the engine makes no overlay processor, so that needs a patch of ours, and the engine must be told
which buffers our side takes.

A rounded window, a film faded or turned, or something translucent over it: composed as ever. So it is a
saving in the common case (a film over the whole screen first), never a rule for the developer.

**Video decoding on the card inside the engine is a separate question** and is not looked at here.

## 5. Memory

**Not to be added to the engine page's figure for an app with an open page.** That figure is the engine's own
share, paid once. The totals below contain it already, and our probe; only "each further page" comes on top.

Every process, proportional set size, all pages shown at 640x480 in one window, software drawing (M, runs
above). A card changes these: pictures move to its memory.

| Pages | Small, arm64 | Small, x86_64 | Heavy, arm64 | Heavy, x86_64 |
| --- | --- | --- | --- | --- |
| 1 | 721 MiB | 520 | 891 | 712 |
| 5 | 870 | 581 | 1382 | 1173 |
| 30 | 1771 | 917 | 4518 | 3950 |
| each further page, 5 to 30 | 36 | 13 | 125 | 111 |

One page's total includes our probe itself (about 300 MiB, most of it the software renderer). The first
proof on macOS had 372 MiB for 2 small views and 701 for 11.

**30 heavy tabs are 4 to 4.5 GB.** A browser must drop pages in the background; telling the engine a view is
hidden is not wired.

## 6. The reading pack

`kit/tests/tools/web-probe/PACK.md`: one folder, `python3 -I run-linux.py reading`, no root, one text file.
It is built by a hosted job (files `pack/`), one for each processor type.

It first says what stops the engine from running at all: the machine's memory page against the library's
alignment (arm64: 64 KiB, so 16 KiB pages load it; whether Chromium's own memory code is content there only
a run shows), and libraries the system lacks. Those it can, it takes from the pack.

## 7. Found on the way

- The engine fetched updates and models for itself on first start. The probe now switches that off
  (`--disable-component-update --disable-background-networking`); a shipped engine must too.
- The engine's library is 2.4 GB (arm64) as downloaded and 272 MB stripped (M).
- A software compositor offers no dmabuf, so no hosted runner can check the card's way.

## Not verified

- Why our window does not draw every picture at 120 a second. The first look: which waits for the other, the
  engine's picture or our next frame.
- A page at the screen's full sharpness on a card: every frame so far had one pixel a point.
- Tearing, which the pack does not look for.
- What Chromium's pool and waiting do, taken from T1659's reading, not from mine.

## What follows for the plan

Decided by the framework's coordinator, 2026-12-26.

- **The ready-made framework carries the building of the component.** Nothing ships a web view until our own
  embedding holds the buffer until we release it and takes our frame times. The two repairs are not made twice.
- **A film on a plane of its own comes later**, after the desktop can put a full-screen app's picture on the
  screen's plane. Until then a film in a page costs the card three draws a picture, and battery on a laptop.
