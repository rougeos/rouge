---
id: T684
title: Gradients: a full-screen one with several stops costs too much
status: done
owner: t389-perf
area: kit
created: 2026-12-23
updated: 2026-12-23T16:32Z
---

## Goal

A gradient over a whole screen costs 6 to 7 ms of a frame's 16.7 on the development Mac's graphics chip.

Found in the lock screen's gold (T310, 2026-12-23): the dark veil over the scene, a gradient with a middle stop, cost more than the scene itself. By the agent's reading, each part between two stops is drawn as a quad over the whole box, so every pixel is worked on several times.

Any app or wallpaper with a large gradient pays it, and an older laptop pays more.

## Done when

- [x] Measured on its own: one full-screen gradient with two, three and four stops, on the GPU painter, before and after
- [x] Each pixel is worked on once, or the reason it cannot be is written down; the pictures do not change

## Log

- 2026-12-23T08:23Z started: Reading how the renderer draws a gradient, then measuring one full-screen gradient alone with two, three and four stops.
- 2026-12-23T08:25Z Cause confirmed by reading the renderer at our pin; not measured yet.
  - A linear gradient of N stops is drawn as N-1 quads, each over the whole box. Outside its own part a quad still computes every pixel, gets zero and blends it.
  - Radial gradients already shrink their inner parts, and the CPU painter already skips the rows outside a part. Only linear gradients on the GPU do not.
  - The measurement needs a real GPU, which only the development Mac has: asked the coordinator.
- 2026-12-23T08:36Z Measured before any change: a full-screen gradient's GPU time grows with its stops, and a gradient's pixel costs over twice a flat one's.
  - GPU time one gradient of 2880 by 1800 pixels adds to a frame, at 60 frames a second (median of 5; the frame without it takes 3.1 ms):
  - flat color 1.3 ms; two stops 2.9; three 4.4; four 7.9. Diagonal: 2.7, 4.2, 8.6.
  - The same drawn six deep, for each layer, so that the chip's clock stays high: flat 0.7 ms; two stops 1.7; three 2.3; four 3.6. Diagonal: 1.7, 2.3, 3.5.
  - Spread of the five frames' figures around the median: within 10% in 11 of the 15 cases, up to 19% in the other four. The third part costs more than the second, and I do not know why.
  - The three-stop veil alone costs 4.4 ms here, not the 7 read in T310, which was over the gold scene.
  - Conditions: Apple M5, on mains power, both displays asleep, nobody at the machine, processor load 4 to 20, nice 15. Main's hosted module, off-screen, nothing compiled, 75 runs in shuffled order. The GPU's time is the total macOS keeps per process.
  - Second cause, by reading: flat fills have a fast pipeline of their own; gradients go through the renderer's general one.
- 2026-12-23T08:41Z The design is approved: narrower quads in the vertex shader, the fragment shader untouched. A pipeline for gradients will be a task of its own.
  - Order: the patch, a check on Linux (the GPU painter's gradients against the CPU painter's), one compile on the development Mac, stills old against new byte for byte, then the 75 runs again.
  - Added by the coordinator: a gradient under a transform or an opacity group, and a box thinner than the stretch between two stops.
- 2026-12-23T08:49Z The patch is written; its first Linux run is started.
  - In the renderer's vertex shader, a part of a linear gradient gets a quad over its own stretch, plus a pixel each side. 39 lines in each of the shader's two copies; the code that colors a pixel is untouched.
  - Simulated in 32-bit floats before any build: 30,000 random boxes (thin, clipped, scrolled far out, two stops at one place). No pixel missed, none drawn twice.
  - For three stops and more, the pixels worked on for each one seen go from 3.09 to 1.09 (median).
  - A lasting check: gpu-pictures has a new entry, gradients, the GPU painter against the CPU painter. It holds the two cases the coordinator asked for (turned, shrunk and half-opaque boxes; boxes thinner than a stretch).
  - The run on the build machine builds three renderers: today's, one broken on purpose, and the patched one, and compares their pictures.
  - Found on the way, not touched: stop positions (from-50%, via-45%) given in one variant have no effect when the direction is in another variant, and the build says nothing. The style README promises an error for a class that does nothing.
- 2026-12-23T08:52Z Waiting for a slot on the build machine: the run is eighth of nine in the line (two run at once). Nothing is compiled on the Mac before it is green.
  - Meanwhile, the "old" pictures for the byte-for-byte comparison are taken with today's module, off-screen: the eight measured cases, the new gradient page at scale 1 and 2, and 80 canvas entries in light and dark (every direction, materials, lock screen, launcher, notifications). All of them come out the same twice.
- 2026-12-23T09:21Z The Linux run is done, 5 minutes in its slot.
  - The patched GPU painter draws the same pixels as today's: 0 different of 2.0 million, on the four pages of gpu-pictures, the new gradients page included.
  - The quad broken on purpose (each edge 1 pixel in instead of out) differs in 10,111 pixels, so the comparison sees that fault.
  - The new check, gradients on the GPU painter against the CPU painter, fails with the patch AND without it: 1.7 to 1.8% of the pixels differ, at most by 188 of 255. The two painters already draw something on that page differently today. A short run is sending both pictures back to find what.
  - The type check is clean.
- 2026-12-23T10:17Z Why the new check failed: the page, not the patch and not a fault in a painter.
  - All the differences were in the two boxes turned by 12 degrees. The CPU painter turns a layer by quarters only; with the GPU ruled out, it draws any other angle upright, as its own notes say.
  - The page now turns them by half, which both painters draw, and hides the scroll bars, which fade between two pictures.
  - The 12-degree boxes stay in the comparison of the old renderer with the new one; there they are the same on Linux, pixel for pixel.
  - The same run (today's, broken on purpose, patched) is queued again. The compile on the Mac waits for it.
- 2026-12-23T10:57Z Second Linux run: the check now tells right from wrong, but the patched renderer was not built in it.
  - Today's renderer passes gpu-pictures.gradients (at most 2 of 255 off the CPU painter, no pixel over the limit); the one broken on purpose fails it (2.1% of the pixels, at most 191).
  - The patched one stopped before its build: the patch now carries a changelog file, and my script did not remove it between two builds. Corrected, and tried here twice in a row on a copy.
  - A third run, with today's and the patched renderer only, is queued. The compile on the Mac still waits for it.
- 2026-12-23T11:17Z Linux is green, so the one compile on the development Mac starts now (nice 15, behind the build lock, against a local copy of the patched renderer).
  - Third run: gpu-pictures passes on today's renderer and on the patched one, the gradients entry included (at most 2 of 255 off the CPU painter).
  - Today's and the patched GPU painter: 0 pixels different on all four pages.
  - The timing runs wait until nobody is at the machine: it is in use now, with a load of 45 to 64.
- 2026-12-23T11:39Z The one compile on the development Mac ran from 11:17Z to 11:39Z, waiting for another build included; the build itself took 683 s at nice 15. The patched shader is in its module. The pictures are compared next, off-screen; the timing waits for an idle machine, and T766 comes before it.
- 2026-12-23T11:46Z The pictures do not change: old and new renderer on the Mac, byte for byte, off-screen.
  - 171 of 172 are the same: the eight measured cases, the gradients page (12 and 180 degrees, at scale 1 and 2), and 80 canvas entries in light and dark (every direction, materials, lock screen, launcher, notifications).
  - The one that differs is explained: 216 pixels in the launcher's search field, the blinking cursor. It differs in the same strip between two runs of the old renderer, and drawn again with the new one it comes out as either of the old pictures.
  - Left: the 75 timing runs, when nobody is at the machine (it is in use, load 57 to 63), and after T766. Then the build's outputs are removed.
- 2026-12-23T13:31Z The Mac timings are still not taken: the Mac was in use each time it was looked at since 11:46Z (idle 0 to 3 s, load 33 to 105). A watch now wakes the agent when nobody has used it for five minutes and the load is under 20. The patch itself is ready: its pictures are checked on both systems.
- 2026-12-23T13:33Z The patch goes into the next joint pin without its timings (coordinator). Its file now carries its message, 3691e5f21; the sources it gives are the same as before. The watch for a quiet Mac goes on for the timings.
- 2026-12-23T15:25Z The timings were started and stopped after 40 seconds: someone was at the Mac. They are taken again by themselves when nobody has been there for five minutes and the display is off.
  - The seven figures it took match last night's, at loads from 15 to 46. So the load may now be up to 50, not 20; the figure is the app's own time on the graphics chip.
  - The old and the new renderer take turns, five rounds each. A round that is interrupted is dropped and taken again.
- 2026-12-23T16:08Z checked: Measured on its own: one full-screen gradient with two, three and four stops, on the GPU painter, before and after
- 2026-12-23T16:08Z checked: Each pixel is worked on once, or the reason it cannot be is written down; the pictures do not change
- 2026-12-23T16:09Z The timings are taken: a gradient of three or four stops now costs what one of two stops costs. Two stops and flat colors did not change.
  - Full screen of 2880 by 1800, the GPU's time for each layer when six are drawn over each other, before and after (medians of 5): two stops 1.77 and 1.78 ms; three 2.35 and 1.69; four 3.77 and 1.72; a flat color 0.79 and 0.81.
  - Diagonal: two stops 1.77 and 1.59 (the figures of the two overlap); three 2.27 and 1.67; four 3.80 and 1.77.
  - Six of three stops went from 53 frames a second to 60, six of four stops from 37 to 60.
  - One layer alone: three stops (the lock screen's veil) 4.7 and 4.1 ms, four stops 7.7 and 4.0. Before and after do not overlap in either.
  - The figures for one layer say less than those for six. Two stops alone took 2.9 ms last night and 4.0 tonight with the same renderer, while six deep both nights agree. Five different cases also came out at 7.1 to 7.3 ms a frame tonight. The chip lowering its clock when it has little to do would explain it; that is not shown.
  - Not explained: one diagonal of four stops alone takes 2.7 ms after the change, less than one of two stops (4.0).
  - Conditions: Apple M5, both displays asleep, nobody at the machine for 14 to 42 minutes, nice 15, off-screen. The two renderers took turns, five rounds each, 75 figures a side, no turn dropped. Load 27 to 53 at the start of a turn, up to 109 during one; the figures do not rise with it.
- 2026-12-23T16:09Z The outputs of the compile and of the pictures are removed from the development Mac; the figures, their conditions and the scripts are kept. Nothing is left to do here before the pin with this patch lands.
- 2026-12-23T16:32Z done

## Result

A gradient of three or four stops costs what one of two stops costs: 2.35 to 1.69 ms and 3.77 to 1.72 ms a frame. On main with the renderer's pin.
