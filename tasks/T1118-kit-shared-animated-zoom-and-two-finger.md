---
id: T1118
title: Kit — Shared animated zoom and two-finger pan for Preview
status: in-progress
owner: t1118-zoom
area: kit
created: 2026-12-23
updated: 2026-12-28T17:22Z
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
  - Open: with the pointer over a scroll bar that shows, Control with the wheel scrolls and does not zoom.
  - Open: a second command while one is under way starts again from no speed.
  - Open: a fling right after a pinch may stop early at an edge.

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
- 2026-12-26T12:53Z Both repairs are in (e798fc9e3), and the hosted trial on Linux arm64 has no failing line.
  - **The picture that went aside.** The view now knows, on each axis, how much of a movement is the person's. A command or a pinch takes the movement over: a glide or a return from the edge that still runs moves the picture no more.
  - Before: Fit chosen in a fling came to rest up to 557 points aside; chosen while the picture came back from an edge, it left the view in 2,465 of 2,473 frames.
  - Now: 0 to 0.5 points in every case (Fit and 50%; at rest, in a fling, on the way back from the near and the far edge, with the fingers still moving; both axes and each one alone), and no frame without the picture.
  - **The scroll bars.** They are now drawn from the picture as it is in that frame, not from the size it will have.
  - Before: from 200% to 300% a thumb changed by 60 to 80 points in one step, where the picture asked for 10 to 13.
  - Now: at most 1 point from the length and 1.3 from the place that the picture asks, in every frame of every case.
  - The bar of a side that comes to fit stays at its full length for its usual half second, and then fades.
  - The core's own tests: 18 of 18, six of them new. The earlier trial of 28 cases still passes at 1x and at 2x. The films of a fling then Fit, a pinch, and 200% to 50% look smooth.
  - Next: the same two findings on macOS with made-up strokes (one hosted run, started), and the canvas module for the round in T643. Not tried by anyone yet: real fingers.
- 2026-12-26T13:03Z The macOS trial ran once (51950508534) and found a fault that the repair had brought in; it is fixed in 6b1856a6b, and tried again on Linux now.
  - **The fault.** A glide that ran into an edge bounced only a little: about 7 points where the scroller goes 46, so the picture stopped hard. The renderer calls the way out past the edge a return as well, and the new rule let a return only bring the picture back.
  - The Linux trial had no case for it, so its clean result was not enough. It has one now: a glide into each edge, in four shapes. The core has a test for it too.
  - **What the run said besides.** After Fit and 50% the picture rests 0 to 0.5 points from its place, from rest and from the return of either edge; the bars are at most 0.9 points from the length that the picture asks.
  - Four of the five failing lines were the check's own: it did not allow the one frame that faded bars need to come back.
  - The fifth was the runner's: it handed over a whole stroke at once, which has no speed to glide with.
  - Fit and 50% during a glide are not judged on macOS yet: the glide had reached the edge before the command came.
  - The canvas module for the round waits for the Linux trial of this head. A second macOS run waits for the coordinator's word.
- 2026-12-26T13:19Z The fixed head (6b1856a6b) is clean on Linux arm64 (gh-51951555889): 176 lines right, none wrong, and 19 of 19 of the core's tests.
  - A glide into an edge now goes past it as far as the scroller does and comes back with it, to 0.01 points in every frame, for the near and the far edge in all four shapes (up to 71 points past it).
  - The second macOS run has started, with the coordinator's word. The canvas module for the round is built as soon as no other build runs on the machine.
- 2026-12-26T13:26Z The second macOS run (51953372430) passes in full on the fixed head.
  - Fit and 50% are now judged there during a real glide too: the picture rests 0 to 0.5 points from its place, as from rest and from the return of either edge.
  - The bars are at most 1 point from the length that the picture asks, in every frame.
  - A glide into each edge goes past it as far as the scroller does, to 0.01 points.
  - Every one of the 60 lines that were red on Linux before the repair is green now. A control run on Linux, with two of the repairs switched off, shows whether the newer cases turn red without them.
  - Not tried on macOS: a pinch (the system has no public way to post one), and pictures that scroll along one axis only. Not tried anywhere: real fingers.
- 2026-12-26T13:29Z The canvas module for the round is built from 6b1856a6b and its stamp matches. The three "Zoom view" entries draw with it off screen, in light and dark.
  - Both coordinators have its name. The next iteration is posted on T643 by the apps' side.
- 2026-12-26T13:40Z The control run (gh-51954224258) turned red where it should: 66 of 126 cases, and the core's new test, with two of the repairs switched off.
  - Together with the run on the unrepaired code, 105 of the 126 Linux cases were seen red without the change. The other 21 were right before too, nearly all of them a picture at rest.
  - On macOS no case was run without the change. The coordinator has the list of the cases, and what to look at in the branch.
  - Now waiting for the owner's trial on T643. The documents, the permanent check, x86_64 and the full run come after it.
- 2026-12-26T13:43Z blocked: Waits for the owner's trial with real fingers in T643's round (revision 6b1856a6b). When they say that it feels right, in this order: - the documents and the permanent check - x86_64, macOS and the full run - the known limit looked at once more: fingers held down and moving while a command goes between two scales that both scroll - a proposal for the renderer to offer what the direct dependency is needed for now, so that it can go The coordinator has read the drawing side of the branch and has nothing against it; the core's side is read then. It does not go into the twenty-eighth build.
- 2026-12-26T13:44Z blocked: Waits for the owner's trial with real fingers, in T643's round (6b1856a6b).
- 2026-12-26T13:44Z The coordinator's word for what comes after the owner says that it feels right:
  - the documents and the permanent check
  - x86_64, macOS and the full run
  - the known limit looked at once more: fingers held down and moving while a command goes between two scales that both scroll
  - a proposal for the renderer to offer what the new direct dependency is needed for, so that it can go
  - It does not go into the twenty-eighth build. The coordinator has read the drawing side of the branch and has nothing against it; the core's side is read then.
- 2026-12-27T04:07Z Owner, 2026-12-27 UTC in T643
  - “- Still bugs when zooming out quickly where the image ends up out of screen. It resets to the center after a while.
  - Let's have some snapping around 100% zoom so that it's easy to find it when zooming on trackpad, and a little harder to exit it.”
- 2026-12-27T04:08Z assigned: t1118-zoom
- 2026-12-27T04:08Z unblocked
- 2026-12-27T04:08Z The owner's second report goes to a new agent, t1118-zoom, on the same branch: a fast pinch out that loses the picture, then the stop at 100%. The last one knew only commands during a glide; no trial has had a real pinch on macOS.
- 2026-12-27T04:08Z started: The owner tried it: a fast zoom out still sends the picture out of view, and 100% needs a stop that is easy to find and a little harder to leave. The fault first.
- 2026-12-27T04:23Z Read the branch and the renderer. Main is merged (local, c2eb55254). Two causes suspected from reading, neither reproduced yet:
  - the end of a pinch that reaches the screen in one frame with its moves leaves the place made for an offset correction that has just been zeroed;
  - a pinch keeps how far out of bounds it took the picture, also once the picture is small.
  - The plan is with the coordinator.
- 2026-12-27T04:32Z Both causes reproduced on the unrepaired head (hosted arm64, run gh-52056533414, synthetic pinch, every drawn frame judged).
  - Gestures drawn as they go: 6 of 6 cases right.
  - The whole pinch with no frame drawn in between: the picture jumps as far as 2553 points out of the view, by exactly the offset correction it had, then springs back. 5 of 6 cases wrong.
  - A pinch that takes the picture past an edge (rubber band, glide): it stays up to 298 points aside while it gets small. 3 cases wrong, and the new core test fails.
  - The real trackpad is still untried: that a quick pinch there lands in one frame is an inference.
- 2026-12-27T04:41Z A third way to lose the picture, and the likely one on a real trackpad (seen in run gh-52057239283): when the last move of a fast pinch and its end reach the screen in one frame, the picture took its small size at once while its place still sprang from where the large one was. It stays off view for the spring's length. The trial's pinches drawn move by move hit it too (one frame, 11 points). Repaired: at a pinch's end both spring together.
- 2026-12-27T04:52Z The stop at 100% is built (local branch, not yet on the zoom view's). In hosted Linux trials with a synthetic pinch it holds for 8 frames on a slow way through, up and down, ends at exactly 100% on whole pixels, is passed by a fast pinch and by commands. Three more jobs run: the repaired code, the unrepaired one under the same judge, and one repair taken out.
- 2026-12-27T05:06Z Linux arm64, synthetic pinch, every drawn frame judged; three jobs on one check.
  - Repaired code (gh-52059189407): 25 of 26 cases right, core 24 of 24. The one line left is one frame right after a rubber band of 354 points, which the scroller itself drew before the fingers pinched.
  - The old code (gh-52059201374): 14 of 26 wrong, up to 2553 points out for hundreds of frames.
  - Only the offset-correction repair taken out (gh-52059211294): quick pinches wrong again, 386 points out.
  - Core faults each turned their own test red: no wear, no stop, fast held like slow, stop beside Fit, rounding worn off, leaving from where the fingers are.
  - On the spring after a pinch, a side that comes to fit can still be off center while it moves toward the center (from a far corner, up to about 125 points for a few frames).
- 2026-12-27T05:16Z The repairs and the stop are on kit/t1118-zoom-view, main merged in (67cd5bdde). The macOS trial (module for the next round, posted strokes, the three entries drawn) runs on kit/t1118-stop-mac-trial. No pinch can be tried on macOS.
- 2026-12-27T05:25Z Ready for the next round on T643: kit/t1118-zoom-view at 67cd5bdde, module of the macOS run 52061667195 (artifact kit-mac-trial-module; its stamp matches that head).
  - macOS: 40 lines right, none wrong: commands, posted strokes, glides into both edges, the canvas opening; the three entries drawn in light and dark.
  - No pinch was tried on macOS, and nothing with real fingers. x86_64, the documents and the permanent check wait for the owner's word.
- 2026-12-27T07:05Z blocked: Waits for the next round on T643 (kit/t1118-zoom-view 67cd5bdde): the owner's trial with real fingers, of the fast pinch out and of the stop at 100%. The head and the module were given to the coordinator.
- 2026-12-28T12:14Z The owner on T643 (2026-12-28): the picture still jumps partly out of view, and the stop at 100% goes.
  - Plan sent to the coordinator: take the stop out, write a check of every drawn frame first, then repair.
  - The stop as built is in commit bd9b827f9, to find it again.
- 2026-12-28T12:27Z Round 3: check written (test/zoom_jump.py, every drawn frame, named and seeded random); a repair drafted (ways stepped a frame at a time, held in bounds each frame); hosted runs of the check without and with it are going.
- 2026-12-28T12:50Z Stopping for a restart: kit/t1118-zoom-view 094d5960a (not finished). Stop out; new every-frame check and repair unproven (gh-52296030399, gh-52296068202 running); J trace not compiled. Left: read runs, prove check red and repair green, macOS module, round.
- 2026-12-28T12:56Z started
- 2026-12-28T12:56Z Round 3 resumed on kit/t1118-zoom-view 094d5960a. First: read the two hosted runs of the every-frame check (both ended red).
- 2026-12-28T13:02Z Both hosted runs are read. The check does its work on the old view, and it also showed a second fault that none of its rules named.
  - On the unrepaired view (gh-52296030399) 100 drawn frames show more of an edge than the frame before, by up to 165 points out of the view; with the repair (gh-52296068202) 3 are left, by at most 8 points, from one more cause found in the core.
  - The second fault is in both: two fingers that go on scrolling right after a pinch make the picture jump up to 650 points in one frame, to the near corner. It stays within the edges there, so the check called it right.
  - Its cause: the view moves the scroller to where the pinch left the picture, while the fingers are down; the renderer's two-way pan (our own patch) keeps the place where the pan began and goes back to it at the next movement.
  - Next: a rule for it in the check (no frame moves further than the fingers did), then the repair.
- 2026-12-28T13:08Z Two repairs written, being checked: fingers that go on after a pinch no longer send the picture to a corner (needs 16 lines in the renderer's two-way pan, as a proposed patch), and a pan stops at the edge of a box that got smaller in the same frame.
  - Hosted jobs gh-52301468707 (with the patch) and gh-52301502514 (without it, expected red on "jumped") have started on 7686d4233.
- 2026-12-28T13:08Z The repair in the renderer is agreed: one commit on our fork, by the piece's agent, once its runs are green with it and red without it.
- 2026-12-28T13:26Z The check now ends and tells the two apart: with the renderer's patch no frame of 15,235 is out of the view; without it, eight named cases fail on "jumped", all of them fingers that go on scrolling after a pinch or during a command.
  - Found on the way, and repaired: the picture jumped and came back when the view was resized during a pinch.
  - The check's corners tested nothing: 3 points from the window's edge is the band for resizing. They are 10 points in now, and a case counts only when the content moved.
  - Running: three seeds, the renderer's own test at the old pin (is to be red), six faults, and the same cases on macOS (kit/t1118-jump-mac-trial).
- 2026-12-28T13:32Z unblocked
- 2026-12-28T13:56Z Three seeds, 68,000 drawn frames, with the renderer's patch: none out of the view. The renderer's own test is red at the old pin (50, 55 instead of 510, 395) and green with the patch.
  - Seen red with their faults: a way not held in bounds, frames that are not stepped, a rest beside the center, a pinch not held, a way off center. Not seen: the box that gets smaller under a fling, because no named case flung to the far edge; one does now.
  - Found on the way: a pan during a pinch at an edge jumped back by as much as it had moved. Repaired, with a test.
  - On macOS the branch and the J trace compile, and the earlier trial's checks (commands, pans, glides, Fit and 50% during a fling) all pass; ways are drawn in 45 to 67 frames.
  - Running again with the judge as it is to stay: three seeds, the old pin, the six faults, and the same cases on macOS.
- 2026-12-28T15:36Z The check found one more way out of the view, and it is closed.
  - A rule that seemed not needed any more (a box made smaller under a fling) was taken out to see: twice in 200 sequences one frame had the picture out of the view, once by 207 points (gh-52314550873). Two fingers that scroll on in the very frame of a pinch's end did it. The rule is back, with a case of its own.
  - kit/joint-62-main is merged in, as kit-coordinator said (T2336 with it): abb5aa37a. There every frame was in the view, and the macOS trial is green with its 80 random sequences (run 52318993543).
  - Two wrong alarms of the check itself were left in 950 sequences; they are mended in c262823b1. Its seven runs are on their way. When they are right: the fork's tag, the pin, the macOS module.
- 2026-12-28T15:40Z The check is red where it is to be and green where it is to be, so the renderer's piece is on the fork: f110fd92, tag pin-2026-12-28d. The pin moves to it on kit/t1118-zoom-view (ddc09b941).
  - With the patch (c262823b1): seeds 2718 and 2 all right, 51 checks each; seed 4 had one wrong alarm of the check (a pinch that takes a way under way), mended in 2f2bffd81.
  - At the old pin: 12 checks red, the picture up to 634 points out of the view, and the renderer's own test red.
  - All six faults put back were seen red, each by the check named for it before.
  - Under way: the same on the pinned head, three seeds, one of them new. Then the macOS module, one run.
- 2026-12-28T16:04Z The pinned head ddc09b941 is right: three seeds, 51 checks each, 700 random sequences, 67,522 drawn frames, none with the picture out of the view (gh-52328240007, gh-52328268364, gh-52328299413).
  - The macOS module's one run is under way: 52332447241.
- 2026-12-28T16:14Z The macOS module of ddc09b941 is made: run 52332447241, kept for three days, for a checkout of kit/t1118-zoom-view.
  - Ready for the owner to try in Preview. The round is not posted by Kit; Apps does it for T643.
- 2026-12-28T16:15Z Accepted by kit-coordinator; the zoom view goes to main with the 65th build, before the owner's try on T643. That round keeps this branch and its module as they are.
  - Next: a landing branch from kit/joint-64 (without the J trace), with docs, a change note and a check of 40 sequences; then the renderer's pin for the 65th, and the macOS module.
- 2026-12-28T16:20Z reworded item 3 of 'Done when'; it was: After design approval check the shared behavior on both Linux targets. Record actual touchpad coverage separately from synthetic events, publish the change for apps and land it.
- 2026-12-28T16:20Z The view goes to main with the 65th build; the round's branch stays as it is for the try on T643.
  - The landing branch is kit/t1118-land (ee0cf8674), on joint 64 as it stood at 16:15Z: the view without its trace key, its page, the change note, the interface's lines, and the check with 40 random sequences instead of 200. How to run 200 is in kit/docs/zoom.md.
  - Three hosted jobs run on it: the core's tests, the types and the packages' tests (gh-52335265796), the check on arm64 (gh-52335289270) and on x86_64 (gh-52335311307).
  - The check waits for the content to rest and no longer for the bars to fade, which was most of its time.
  - The renderer's pin for the 65th: the unused launch token of an overlay is taken out in a commit on the fork, not tagged yet. The two proposed patches of T2395 and the one of T2427 apply together on it and touch no file in common.
  - The faults that stay are open lines under the third item.
- 2026-12-28T16:24Z T2395's two renderer patches are final (d281e370b) and are committed on the fork's local branch, each signed: 749c9af0 the kept item, d0c59187 the places of the cells.
  - Not tagged and not compiled there yet: the tag waits for T2427's patch, until 19:30Z at the latest.
  - kit-coordinator settled the order in the 65th: this pin, then T2427 with its stored trees, then T2395. The VoiceOver trial's module is made from T2395's branch.
- 2026-12-28T16:54Z The landing branch's check: x86_64 is right, 51 of 51, its first run there (gh-52335311307, 40 random sequences, 1,309 frames that moved). The same job's tests of the core and the renderer passed.
  - arm64 has one red line of 51, sequence 38 (gh-52335289270). It is a wrong alarm of the check and not a jump: the frames lie on the straight line to the command's goal, plus what the fingers moved.
  - Fit and then 100% were asked for 1 ms apart from a scrolled 200%, so that line is no zoom about a point of the view, which was all the check knew. It knows the straight line now, and is held to every earlier record, the six faults' among them, before it runs again.
  - T2427's renderer patch is final (ccc856585) and committed on the fork's local branch (7dcd3452). Its commits are taken one by one, as its branch stands on the zoom view.
- 2026-12-28T16:58Z The check's repair is on kit/t1118-land (bde168db6). Over the 58 earlier records it withdraws a few alarms of a jump and leaves five of the six faults exactly as they were.
  - Running on it: the default check on arm64 (gh-52341979957), 250 sequences from another seed (gh-52342008371), and two faults put back (gh-52342048909).
  - The job with the core's and the packages' tests had not ended after 38 minutes. It is stopped and split in two: gh-52342201280 and gh-52342221468.
  - kit-coordinator lets T1790's patch into the pin, after T2427's, if its run shows its new check red without it and green with it. It is committed on the clone (6fa58996) as one commit that can be left out.
  - The order in the pin: T2395's two, T2427, T1790, T2429, T2430. The tag comes at 19:30Z at the latest, with what is proven by then.
- 2026-12-28T16:59Z Two findings from the stopped job (gh-52335265796).
  - A real fault of the zoom view's own: the core's test an_element_stays_small was red. The new prop made each element of every app 320 bytes, and 280 is the most it may be. It is kept with the rare props now (a2c7c4617), and nothing else changes. The round's branch has it as it was.
  - The packages' tests waited for the native module, which that job had not built. The new job builds it first.
  - The interface's list holds the view's operation, request, event and prop; its number stays 1.0.
  - Running on a2c7c4617: the core's tests (gh-52342492548), types and five packages' tests (gh-52342515573).
- 2026-12-28T17:16Z All of the landing branch's hosted jobs are read and right (arm64).
  - The default check: 51 of 51 (gh-52341979957). Another seed, 250 sequences: 51 of 51, 7,640 frames that moved (gh-52342008371). Two faults put back were both seen red (gh-52342048909). All three at bde168db6.
  - At a2c7c4617, with the prop among the rare ones: all of the core's tests (gh-52342492548), types and the tests of five packages (gh-52342515573).
  - Not run again since the check's repair: x86_64, whose first run was right before it, and the other four faults, whose records the repaired check judges as before.
  - Next: joint 64's last state at 17:30Z, on which the pin's branch and then this one are cut.
- 2026-12-28T17:22Z The 64th is on main, and main is the base now (642944739): the joint branch holds work that is not on main. The zoom view's own change applies on main as it is.
  - The pin's branch is cut from main and written, but for the commit and the tag.
  - Before the tag, all of the pin's patches as they stand, T2429's and T2430's among them, are built and tried together: kit/t1118-pin-trial, gh-52346584055. They apply together, and no two touch the same file.
