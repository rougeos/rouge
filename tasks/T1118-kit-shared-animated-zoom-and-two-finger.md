---
id: T1118
title: Kit — Shared animated zoom and two-finger pan for Preview
status: in-progress
owner: t369-scroll
area: kit
created: 2026-12-23
updated: 2026-12-26T12:22Z
blocked: Waits for the round on T643, where the feel of the zoom and the pan is judged. Nothing is asked here.
parent: T643
preview: canvas kit/t1118-zoom-view: Zoom view: a large picture; Zoom view: a page; Zoom view: a small picture
---

## Goal

Owner, 2026-12-23, in T643

Just one thing: let’s animate the zoom in/out. And make sure we properly support 2 finger zoom and 2 finger pans in the zoomed image. These should be kit primitives.

Preview has a centered picture inside a scroll view with free panning at explicit scales. Fit draws a different element. A pinch over either currently does nothing, and a zoom button changes size in one step. The canvas has its own zoom behavior.

Give apps a shared Kit primitive using T1025 and T134. Keep zoom about the gesture point, pan freely when enlarged and let a command animate to a scale. The viewer needs to know when a gesture settles to sharpen the image without decoding at every frame.

## Thread

- 2026-12-24T01:13Z agent, state: To try the control by itself, open the preview. How the zoom and the pan feel is judged on T643, in Preview's round: nothing is asked here.

## Done when

- [ ] Agree the public Kit interface and share a local sample with Apps for T643. Reuse existing input, motion and reduced motion support. Keep app commands, scale limits and document decoding with the app.
- [ ] Show animated in and out and direct two-finger zoom and pan, including a diagonal gesture and all four edges. Let a new gesture interrupt motion. Keep the point under the pinch stable wherever the bounds allow it.
- [ ] After design approval check the shared behavior on both Linux targets. Record actual touchpad coverage separately from synthetic events, publish the change for apps and land it.

## Log

- 2026-12-23T23:55Z assigned: t369-scroll
- 2026-12-23T23:55Z started
- 2026-12-23T23:56Z started: Reading what the canvas does for its own zoom and pan, T674's lessons, and what the renderer can do without a commit a frame. A short interface note for the coordinator and Apps comes first.
- 2026-12-23T23:58Z The interface is proposed to the coordinator and to Apps: a component ZoomView, with the names still open.
  - The app gives the content's size at 100%, the zoom (Fit or a number), its limits, the insets and where tall content begins. It hears once when everything is at rest: the scale, the part in view and the point in the middle.
  - A handle takes a command about a point, and says where the view is going, for steps and key repeat.
  - Fit is a choice of its own, also when it comes to 100%, and can be reached when it lies under the smallest step.
  - What the renderer can do, from reading its source and not yet run: all of it on the interface thread, with no commit a frame and no change to the renderer. What lacks is in our own backend, so this needs Rust that main's module does not have.
  - The first thing to prove is that the size, the scale and the offset of a pinch land in the same frame. Next: a branch from main with a canvas entry on a generated picture.
- 2026-12-24T00:12Z The first version is on kit/t1118-zoom-view (f83092d4c), and a hosted trial of it is running. Nothing of it is measured yet.
  - The component is ZoomView, with three canvas entries: a large picture in Fit, a small one at 100%, and a page that starts at its top.
  - The content is laid out once and drawn by a live scale and place. The box that gives the scrolling its room is laid out at the end of a pinch, or at the start of a command.
  - The trial reads every drawn frame, at scale 1 and 2: how far the point under the fingers moves, all four edges, a diagonal pan, quick steps, and each way that one motion takes over from another. It also finds a mark in the picture itself, so that the proof is not only the renderer's own numbers.
  - The arithmetic alone passes its ten tests, Apps' example among them. Centered content sits on a whole pixel, so in that example the part in view starts at 120.67 and not at 120.
- 2026-12-24T00:21Z The rule for telling the app is settled with Apps and the coordinator, and written: each command and each gesture ends in exactly one report, also when it ends where it began; a new layout is told only when it shows something new.
  - It is in the core, with plain tests for a command there and back, a pinch there and back, and a zoom that only comes back from the app (12 of 12 pass).
  - The first hosted trial stopped at a compile error, since fixed. The second is running; nothing is measured yet. The next one adds the round trips and a window that changes size.
- 2026-12-24T00:25Z The rule asked for first holds: in a pinch from Fit to 150% the point under the fingers is off by at most 0.485 pixel at scale 1 and 0.344 at scale 2, in every drawn frame (hosted arm64 run 51471116481, synthetic pinch).
  - That run also showed a fault: after a pan the view was never at rest for the app, as it did not hear the fingers lift. It now does, from the window's own events.
  - The centered side is no longer rounded to a whole pixel while the fingers move, only at rest. The next run (51472712075) measures both, with the round trips and a window that changes size.
- 2026-12-24T00:32Z The third hosted run (51472712075, arm64, synthetic input) shows the view doing what was asked, at scale 1 and 2:
  - a pinch keeps its point within 0.032 pixel in every drawn frame;
  - a command in, and back to Fit, runs on the spring with its point still, and is told once;
  - four quick steps count from where the view is going;
  - a command or a pinch there and back is told once;
  - a window that changes size keeps Fit in Fit, and a scale keeps its middle;
  - past the largest scale it gives a little and comes back;
  - a pinch stops a glide, or a command, where it is drawn;
  - Control with the wheel goes in a step, and with reduced motion a command lands at once.
  - All four corners were reached exactly, by diagonal pans too. The run marked these pans, the small scale and one reading of the picture as wrong: the trial's own expectations were (a reversed sign, a scale rounded by the protocol, a reading good to half a pixel). They are corrected.
  - The fourth run (51473902665) repeats all of it and adds a pinch and a pan over the view in the focused canvas.
- 2026-12-24T00:40Z The fourth hosted run (51473902665, d434b46a3, arm64, synthetic input): 56 checks of 56 pass, at scale 1 and 2 and in the focused canvas, and 12 of 12 plain tests.
  - In the focused canvas a pinch and a pan over the view go to the view, and the stage does not move, also with the stage zoomed in.
  - Not covered yet: macOS, where the view has not been built or run, and any real trackpad. Asked the coordinator for one macOS trial, then for the native build that the owner's preview needs.
- 2026-12-24T00:44Z The coordinator agreed to one macOS trial before the native build for the owner's preview. It is started, on a branch that is never merged (kit/t1118-mac-trial): the view's commands, and pans by posted strokes with the lift and the system's momentum. It has no pinch, as nothing public can post one there.
- 2026-12-24T00:50Z The first macOS trial (51475815268, posted strokes): the module builds, the four corners are reached, a quick stroke glides and is told once at its end, resting fingers tell nothing until they lift, and a pan during a command keeps both.
  - Not settled: commands landed at once instead of moving. The hosted machine may ask for reduced motion; the second run reads that setting and measures with it off and on.
- 2026-12-24T00:57Z The second macOS trial (51476825689, posted strokes): 13 of 13 zoom checks pass.
  - The commands had jumped in the first one because the hosted machine asks for reduced motion (the setting reads 1). With it off they run on the spring and are told once; with it on they land at once.
  - Still open: a real pinch on macOS, which nothing public can post. Linux has it from a synthetic one; the owner's round is the first real one.
  - Asked the coordinator for the one native build on the Mac (d434b46a3), which the owner's preview needs. No Rust of the framework has changed on main since the branch began, so the same module serves the apps' branch.
- 2026-12-24T01:02Z The entries were drawn off screen on macOS with the module the hosted trial built, so nothing was compiled on the owner's Mac. The page, the small picture and the large one in dark are drawn. The large one in light came out blank, 5 times of 5.
  - That is the picture tool and not the zoom view: main's own module, with no zoom view, leaves the same large picture blank in its first shot too (2 of 3 plain entries). A red box and words inside the zoom view are drawn. In a real window on the hosted machine the picture is there, seen after the gestures.
  - A third macOS trial is running, in which the build writes the stamp of what it was built from, so that the owner's preview can use its module.
- 2026-12-24T01:05Z The third macOS trial (51478091237) passes 13 of 13 again, and its build wrote the stamp of its sources. The stamp matches the branch (d434b46a3), so the owner's preview can use that module: nothing was compiled on the owner's Mac.
  - The apps' coordinator has the branch, the names and the notes for Preview's round (T1120).
  - The round is not posted yet: it waits for the coordinator's look at the pictures.
- 2026-12-24T01:10Z The apps' coordinator posted Preview's round on T643, on this branch's zoom view (d434b46a3) and the module of the hosted trial. The owner's first real pinch may come there; Apps pass on what is said about the gestures.
  - The branch stays as it is while that round is open: a change to its Rust would need another module.
- 2026-12-24T01:13Z preview: canvas kit/t1118-zoom-view: Zoom view: a large picture; Zoom view: a page; Zoom view: a small picture
- 2026-12-24T01:13Z The coordinator looked at the off-screen pictures: right. The preview of this task is set, with no round of its own: the feel is judged on T643, and what the owner says there comes through the apps.
  - The picture tool's blank shot has its own task, T1146.
  - One more macOS trial is running: it captures the focused canvas just opened, before anything touches it.
- 2026-12-24T01:18Z The macOS run that opens the focused canvas and leaves it untouched (51480314508) passes, 14 of 14. The large picture is there in the capture 0.3 s after the entry appears and in the one 1.7 s later, which looks the same.
  - Covered: the first entry, light, on a display at 1x.
  - Not covered: a display at 2x, which is where the picture tool left the large picture out (T1146); dark; the other two entries just opened.
  - The entry is cut off at its right side in these captures: the trial's window is 1000 points wide, for the hosted machine's small screen. The preview opens at 1440 by 900, where the entry of 760 points has room.
- 2026-12-24T02:58Z blocked: Waits for the round on T643, where the feel of the zoom and the pan is judged. Nothing is asked here.
- 2026-12-26T12:02Z The owner on 26 December in T643, “When zoomed smaller than window size, there's a bug where the content disappears to the right. In the same way, zoom to fit is glitchy.” Also, “When zooming in/out, the scrollbars don't change size seamlessly.”
  - Try Zoom view, a large picture, at 200%. Pan right, then choose Fit or 50% before motion settles. Repeat at rest. Compare the fitted axis with an axis that still has overflow.
  - T1120 traced a possible offset correction on d434b46a3. An old horizontal offset of 648 applied as a pan when the width fits can turn a centered x of 216 into 864. This needs confirmation on the native view. Check the scrollbar range against the animated picture too.
- 2026-12-26T12:02Z started: The owner's words of 26 December on the zoom are in: content goes off to the right below the window's size, Fit is glitchy, and the scroll bars do not change size with the zoom. Finding the cause before any change.
- 2026-12-26T12:10Z The branch is on today's main, and a trial of the two findings runs on the code as it was seen.
  - It chooses Fit and 50% from 200%: at rest, in a fling, in the return from each edge and with the fingers still moving, on both sides together and on each alone. It also closes a pinch that scrolling goes on after.
  - In every drawn frame it reads where the picture is and how long each bar's thumb is.
  - What the code says so far:
  - **The picture that goes away:** when Fit makes the scrolled box smaller, the offset falls back to 0. If a fling or a return from an edge is still running, that fall is taken for a pan by the person and moves the picture by as much.
  - **The bars:** they take the final length when a command starts, and none during a pinch, as only the picture is on the spring.
- 2026-12-26T12:22Z Both findings are reproduced on the code as it was seen, in a trial that chooses Fit and 50% from 200% (gh-51945754823).
  - **The picture that goes away**
  - At rest, all is right.
  - In a fling, Fit leaves the picture 557 points to the side and 292 down.
  - In the return from the near edge it leaves the view altogether and stays out.
  - In the return from the far edge it rests 72 points to the side.
  - With the fingers still moving, 255 points.
  - **The bars**
  - From 200% to 300%, the thumb goes from its first length to its last in one frame: 76 points at once, where the picture asks for 12 at most.
  - In a pinch it does not change at all until the fingers lift.
  - Towards Fit it is gone in one frame.
  - Both are repaired in the code, and the same trial runs on that now.
