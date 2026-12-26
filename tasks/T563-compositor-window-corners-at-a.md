---
id: T563
title: Compositor: window corners at a fractional scale on the cpu painter
status: done
owner: t530-blur
area: kit
created: 2026-12-22
updated: 2026-12-23T16:32Z
---

## Goal

On the cpu painter at a fractional scale (seen at 1.5), a window's rounded corners are drawn from corner pieces that are resampled, so they are soft, about 4 pixels wide, and no longer follow the exact curve. With the blur behind a window (T530) it shows as a small light square at each corner of a dark material, between the soft piece and the material's exact cut.

Scale 1 is clean on both painters, and the gpu painter is clean at 1.5 and 2. So this is the fallback painter only.

Corrected 2026-12-23: at scale 2 the fallback painter leaves a real app's window (Files) with square corners. A virtual machine without a graphics card meets it, so scale 2 comes before the fractional scales.

It is not fixed inside the blur's work: the corner pieces are drawn for the output's real scale, or the corner is cut as the material's is.

## Done when

- [x] The corner of a framed window on the cpu painter at 1.25, 1.5 and 1.75 follows the same curve as at 1 and 2, within one device pixel, with and without a material behind it; a picture check for each
- [x] The frame's cost on the cpu painter is measured before and after

## Log

- 2026-12-23T08:46Z Seen on T530's pictures, 2026-12-23: on the software painter at scale 2, a real app window (Files) has square corners; the GPU painter rounds it. So scale 2 is not clean on both painters. Likely T377's known limit, a window whose buffer goes through a viewport; the compositor's own reason follows from T530's agent. A virtual machine without a GPU meets it.
- 2026-12-23T08:55Z Correction to the goal's line that scales 1 and 2 are clean on both painters: on the cpu painter at scale 2, our own app's window has square corners (seen on Files, light and dark, 2026-12-23, T530).
  - The gpu painter at scale 2 is round, and so is the cpu painter at scale 1. The test client's window is round on the cpu painter at scale 2, so the corner masks work there.
  - It is older than T530's fix of the chrome: pictures from before it show the same.
  - With a material the corner shows the tint over a backdrop not blurred, since the blur is cut to the rounded outline and the window is not.
  - Likely cause, from reading the code, not confirmed: the mask path refuses a buffer shown through a viewport (mask_refusal in desktop/compositor/src/frames.rs), the limit T377 states.
  - The compositor says its reason once in its log (cannot round its corners on this renderer): to be read from the next run that keeps that log.
  - Who meets it: a virtual machine at scale 2, which is how people will first try the system (kit coordinator).
- 2026-12-23T10:33Z assigned: t530-blur
- 2026-12-23T10:33Z Given to the agent that did the blur, scale 2 first: a virtual machine without a graphics card shows our own apps with square corners.
- 2026-12-23T10:33Z started
- 2026-12-23T10:42Z Started on kit/t563-cpu-corners, from main 498922b59. Before any change: the unchanged compositor is being built in the arm64 Linux machine, to get its own word for the square corners of a real app's window at scale 2, and today's corner and frame cost at 1, 1.25, 1.5, 1.75 and 2.
- 2026-12-23T10:43Z The cause is confirmed, from the unchanged compositor's own log (main 498922b59, cpu painter, a real app's window from the components' app, not the test client).
  - At scale 2 and at 1.5: 'cannot round its corners on this renderer (its buffer is cropped or scaled by a viewport): they stay square', radius asked 18, radius drawn 0. At scale 1: 18 drawn, no such line.
  - So at fractional scales too our own apps have square corners there; the soft resampled corner is what a client with a plain buffer gets.
- 2026-12-23T10:45Z Design sent to the coordinator before code: the exact cut on the cpu painter too, as the gpu painter and the material have it (render.rs, RoundDraw for pixman), in place of the mask path.
  - Each corner's square is drawn at the output's pixels, multiplied by the design curve's coverage, and put in place: any buffer, any scale.
  - Not in frames.rs and the painter alone: also render.rs and one line of backend.rs; none of clients.rs, state.rs, globals.rs, activation.rs.
- 2026-12-23T10:58Z The cut is written and builds; unit tests 172 of 172, three of them new or for it (the cpu painter's corner is the design's curve at the radii of scales 1 to 2, partly off the output, too small for its radius, darkened; and a partly redrawn corner is the same picture).
  - The coordinator agreed the design and asked for more: one cut for both painters. Done that way: the gpu painter without its program cuts as the cpu painter does, and the old mask path, with its raw copy of the client's memory, is out.
- 2026-12-23T11:23Z The cut now covers only what is redrawn in a corner, so many small surfaces over one cost what they cover.
  - 172 of 172 unit tests. The check's corner steps are rewritten to judge both painters against the design's curve at 1, 1.25, 1.5, 1.75 and 2: pixman passes both; OpenGL ES passes the corners.
  - Found by the new step, and the same on the unchanged build, so not from this change: on OpenGL ES a translucent window shown through a viewport shows its bare tint, as if nothing were behind it. Being narrowed down.
  - Cost, side by side, on a busy machine (load about 37, so only a first figure): on pixman at 2 a repaint of a window that was square before is 0.13 ms more, 0.20 ms more with a material. To be measured again when it is quiet.
- 2026-12-23T11:31Z Narrowed down: the translucent window drawn opaque on OpenGL ES is a flaw of the compositor library at our pin, not of the material nor of this change. When a surface's new shared-memory buffer has the size of the one before, the texture is reused with its old mark of having no alpha. So a window that goes from an opaque buffer to a translucent one of the same size is drawn opaque. A window drawn by the graphics card itself is not concerned by this code.
  - It is left as it is and goes to the coordinator; the check avoids it, and now judges the material's own color too.
  - The code, the checks and the documents are written. Waiting for a slot of the shared build lock (all three held by other agents' runs) for the corner and material steps.
- 2026-12-23T11:39Z The corner and material steps pass on both painters: 238 checks, 0 failed, on the arm64 Linux machine (corners_any, corners_review, materials; at 1, 1.25, 1.5, 1.75 and 2, and OpenGL ES without its rounding program at 1.5 and 2).
  - Not a pass: the bound on 6,000 small surfaces stacked over a corner is UNJUDGED on OpenGL ES, the machine being loaded. To be measured again.
  - Pictures looked at on the cpu painter: a window half off the output, an opaque corner over a material, a material's own corner, each at the five scales, and the scale set from 2 to 1.5, 1.25 and 2 while shown. The corners are clean in all of them.
  - Found while looking, there before this change and not touched by it: on the cpu painter at 1.25, 1.5 and 1.75 the shadow has a straight step where its corner piece meets its edge piece, 8 to 10 of 255. None at 1 and 2, none on OpenGL ES.
  - Now running: clippy, the unit tests, the other steps the change touches, and the new step on the unchanged build, where it must fail.
- 2026-12-23T12:12Z The new corner step fails 26 times on the unchanged build, as it must, and passes on the new one. Clippy is clean and the unit tests pass (172).
  - Cost on the cpu painter, the two builds in turn on a quiet machine, 2,000 frames a case, one 300 x 200 window at 2:
  - a whole frame where the window was square before: 0.21 ms more (0.21 to 0.30 by the statistic taken); with a material 0.15 to 0.18 ms more;
  - a repaint of the window by its app: 0.04 ms more where both are round, 0.15 to 0.17 where it was square.
  - At 1, within the noise (under 0.1 ms).
  - It is at the limit the coordinator set (0.3 ms), so a saving is being tried: the pixels wholly inside the curve are no longer multiplied.
  - Of the 17 other steps, nine checks failed on a busy machine: six bounds on frame time, and three without a clock (scale_ways on both painters, scale_follow on OpenGL ES). They are now run on the unchanged and the new build in turn, to know whether the change has a part in them.
- 2026-12-23T12:15Z Waiting for a slot of the shared build lock since 12:10 UTC, for the last comparison of both builds. The coordinator has the state, the cost and the two older faults.
- 2026-12-23T12:16Z The coordinator's rulings: the shadow's step and the library's texture mark are tasks of their own, not part of this one. The cost at the limit is accepted if the saving does not help. The three failures that are not times are to be explained on both builds before the head is sent.
- 2026-12-23T12:52Z The three failures that were not times are explained, on both builds; none comes from this change.
  - scale_ways: the check's client has 50 ms to hear the new scale; late, it answers and draws at the old one. It fails on the unchanged build too (all three rounds). The 34,229 pixels seen once are exactly what the new build shows when the client is made to draw at the old scale; the unchanged build shows 34,455 the same way.
  - scale_follow: 'no content' also stands for 'no picture within 8 seconds'. Starved of processor time, both builds give the same words at the same place, and the right color a moment later.
  - The six bounds on frame time: with the machine quiet, server_frames, shapes, stuck and desktop_corners pass on the new build (313 checks, 0 failed). Six windows on the cpu painter, 7,000 frames each: the usual frame 1.09 ms before and 1.15 after; the slow ones as many on both builds.
  - The saving on pixels inside the curve is in (6fef0ad65). A whole frame at 2 then read 0.15 ms more where the window was square and 0.06 with a material, on a busier machine.
  - main is merged into the branch (one conflict, in the check, where main had changed a comment); it is being built and checked before it is committed.
- 2026-12-23T13:24Z main is merged into the branch (1e44f507e, signed). On the merged tree: 180 unit tests, clippy clean, 16 steps on both painters: 922 checks pass, 6 failed.
  - One without a clock, scale_after on the cpu painter: a window still at its old size after a change of scale. It gives the same words on the unchanged build (3 runs of 10) and on main alone (1 of 10), and on all three when starved of processor time. The check's client has 50 ms to hear its new size, as in scale_ways.
  - Five time bounds with other programs busy on the machine. The one on binds passed twice since. The four on frame time failed again; six server-framed windows are being measured on the unchanged build, main alone and the merged one in turn, before the head is sent.
- 2026-12-23T13:24Z checked: The corner of a framed window on the cpu painter at 1.25, 1.5 and 1.75 follows the same curve as at 1 and 2, within one device pixel, with and without a material behind it; a picture check for each
- 2026-12-23T13:24Z checked: The frame's cost on the cpu painter is measured before and after
- 2026-12-23T13:33Z Two findings by an outside reader on the blur of T530 (blur.rs), older than this change, given to me to judge within T563. Both are right; the fixes are written, not yet built.
  - A material redrawn in more than 64 pieces was drawn over the box of them all, so also over pixels in front that nobody redraws. Now past 64 the pieces are kept as they came: the library's damage never overlaps (read in its shaper), and a union by rows would only cut them smaller.
  - A material wholly behind an opaque window was skipped even when a translucent window between the two still read it for its own blur. Now it takes part then, and only then.
  - Each has a unit test; the second also a picture check in the materials step, which must fail on main's build.
  - The rest of that reader's findings are T816's; the lines are agreed with its agent.
- 2026-12-23T14:00Z Head for the hosted run: 3083b277c, pushed, with main of today merged (T511 and T609 in it).
  - The two findings on the blur are repaired, each with a unit test and a picture check that fails on main's compositor and passes here, on both painters. 65 separate damages from one client: 14,032 pixels of its window lost before, 0 now. A covered material that a window between reads: that window differed by 17 to 19 levels before, 0 now.
  - On the merged tree: 204 unit tests, clippy clean, 409 checks pass in the seven steps these changes touch; one bound on frame time failed with other programs busy.
  - Six server-framed windows, 2,400 frames a build, the unchanged one, main alone and this branch before the two repairs, in turn: median 2.13, 2.09 and 2.14 ms on the cpu painter, 21.3, 21.5 and 20.2 on the other. So the server-framed bounds that failed here are the machine's load.
  - Not seen: a real GPU, and the steps' times on a hosted runner.
- 2026-12-23T14:50Z On it again after the stop. Next: main merged (T810, T816), then one desktop run on that head.
- 2026-12-23T14:53Z On top of 3083b277c: a surface wholly behind an opaque one of its own window is left out of the scene, and the lists a surface sends are bounded. Main merged (T810, T816). Pushed as 65061a934 [skip ci]; one desktop run on it next.
- 2026-12-23T15:03Z Head 8c2b5b61a (main merged again, T809), desktop run 51363405451 started by hand.
  - The one reading of 15 of 255 at a corner on OpenGL ES, seen once on a busy machine, is explained: until the painter's shadow is there the compositor draws its own, which shades what is behind a corner. Pictures taken from the opening on read 15 with that one and 1 after it. The check now waits for the painter's.
- 2026-12-23T15:16Z Desktop run 51363405451 on 8c2b5b61a is green: all four parts and the touchpad job, 3,608 checks pass, 0 failed, 0 unjudged, 221 unit tests.
  - A surface behind an opaque one of its own window gets one callback a second and is back in the next frame; a false claim changes 0 pixels outside its window; the lists a surface sends are bounded. Both painters.
  - 6,000 small surfaces over a corner on the cpu painter: 4.28 ms, 4.20 ms in the middle of the window (15.76 and 6.43 in the run before).
  - Not verified: a real graphics card.
- 2026-12-23T16:32Z done

## Result

Window corners are cut by the pixel at every scale, on both renderers. On main as 46d500b7d (kit run 51369987559 and desktop run 51369995958, both green).
