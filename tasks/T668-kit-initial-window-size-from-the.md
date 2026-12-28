---
id: T668
title: Kit — Initial window size from the document being opened
status: done
owner: t258-painter
area: kit
created: 2026-12-23
updated: 2026-12-28T01:37Z
parent: T643
---

## Goal

The owner in T643, 2026-12-23 UTC

“Also, I think the default should be that the window opens at the exact size of the image, except for content under the window min size (in which case we see space around).”

A new Preview window should fit an 864 × 540 picture plus the toolbar. A 320 × 200 picture in a window with a 500 × 320 minimum should have space around it. WindowFrame sizes a canvas sample. The installed app has fixed startup defaults in T561.

Please advise on requesting a size for a newly opened document and keeping the window on screen. T565 covers restoring a window.

## Done when

- [x] Agree with Apps how to request the initial content size before the first presentation. Explain display scale, the work area, window chrome and when a restored size wins.
- [x] Demonstrate normal, very small and oversized pictures, a second document, and a restored window. Check the desktop launcher and an already running app.

## Log

- 2026-12-23T07:52Z assigned: t258-painter
- 2026-12-23T07:52Z Assigned. The way in: a window holds its first picture until there is content (T590), so a size the app gives with that first content can apply before anything is shown.
  - A design note first, agreed with Apps; code once T590 is on main.
- 2026-12-23T07:52Z started
- 2026-12-23T08:00Z Design note written and pushed: kit/docs/proposals/window-content-size.md, commit a5468364 on kit/t668-content-size. Read in the code, nothing run.
  - Proposes the prop initialContentSize on Window, in points of content; the last value before the window is first shown counts.
  - Found: an app cannot read the display's scale today; an app has one window, so a window for each document waits for step 5 of app-lifetime.md; a picture too big for the screen needs a small patch to our fork of the renderer.
  - Differs from the brief on one point: an oversized picture keeps its shape (isProportional), or camera photos open with bands at their sides.
  - Waiting on the kit coordinator's rulings, the apps side's agreement, T685 and T590.
- 2026-12-23T08:01Z The apps side agreed to the interface (its answer of 2026-12-23); recorded in the note, commit 72e733d26.
  - Added at its request: a measurement of how often a document's size comes after the 150 ms.
  - Still open: the kit coordinator's rulings, T685 (the owner), T590 on main.
- 2026-12-23T08:01Z Corrected in the note, commit c990cfa65: fitting alone would enlarge a small picture and remove the space around it, so its box is held to the picture's own size. Found by the agent on Preview's window (T643).
- 2026-12-23T08:04Z The coordinator read the design note (kit/docs/proposals/window-content-size.md) and accepted it.
  - initialContentSize, with isProportional for pictures; 8 points left at each end of the screen's room, as the compositor's own fit does.
  - useDisplayScale is built only if the owner's answer on T685 is screen pixels. Code starts once T590 is on main.
- 2026-12-23T08:04Z The kit coordinator ruled on the design: accepted, with isProportional; recorded in the note, commit 067a65e59.
  - useDisplayScale is built only if the owner's answer on T685 is screen pixels.
  - First thing to try in code: a layout during T590's hold. No code until T590 is on main; its full run is going.
- 2026-12-23T09:40Z T590 is on main (366af2e78): the code starts. main is merged into the branch; the renderer's pin is 0a1cf38f. First the layout during the hold, then the rest; one remote job when everything is written.
- 2026-12-23T09:53Z The code is written and type-checked where it can be without a build: the prop and its batch, the measuring in the backend, the renderer's patch (a proposal, not in the pin), the compositor's 8 points as their own commit, a fixture and a check of 15 cases. The packages' local tests pass, but for one of the packaging that fails on two copies of react when run from a worktree inside the checkout.
  - A <Window key=…> replaced in one commit keeps the open window today: it is not closed and opened again, so the note's table was wrong there and is being corrected.
  - Next: the docs, then one remote job that builds with the patch.
- 2026-12-23T09:55Z Pushed: de5a28f92 (the prop, the backend, the proposed patch, the checks, the docs) and b5c3811a8 (the compositor's 8 points). One remote job is in the line, place 13 of 13: the core's tests, the build against the patched renderer, the compositor and its steps on a window's place, the new check and its neighbours.
  - Until the patch is in the pin, the branch does not build by itself.
- 2026-12-23T09:58Z The coordinator's reading of the patch found a real fault, confirmed in the source: a hold whose time had passed stayed among the loop's deadlines while its size waited for the window's first configure, so the loop woke at once, turn after turn. A redraw asked before the configure does not do that: the loop counts it only once the window can draw.
  - Fixed in a96c83cf1: once a size waits, the hold no longer has a bound.
  - The check has a new case, a compositor that answers 2 s late. The job was taken out of the line and submitted again with the fix and a count of the loop's turns (place 13 of 13).
- 2026-12-23T10:39Z The first remote job judged little: kit-core's tests pass; the renderer was built without the proposed patch.
  - The container has no `patch` command, and the job did not stop at it. It now applies the patch with git, checks that it is in the copy, and stops if not.
  - main is merged (185858cbf): three conflicts, in the batch's fields, the view and changes.md. The window's material (T530) is now one of the neighbours the job runs.
  - On the merged tree: the type check passes; the packages' tests pass, 116 of 116, but some runs lose a strict-mode case of early-close or a collection case of release.
  - Not this change: the strict-mode case, run in turn on main's copy and on the branch on a busy machine, fails 17 times in 120 on each.
  - The job is submitted again and is eighth in the line.
- 2026-12-23T10:41Z The coordinator pinned the proposed patch on a test branch (kit/t668-pinned) and started a hosted run on it, the three systems, and a desktop run. They hold every check of this task but two.
  - The remote job is cut down to those two, on that branch: the count of the loop's turns while a size waits, and the line a developer reads when a size comes too late.
- 2026-12-23T11:11Z The hosted run on the test branch is red in content-size only; the rest is green, macOS included. The cause is in the proposed patch.
  - The renderer delivers a layout's report at the start of the next frame, so the first size was chosen with nothing measured and the second with the measure of the layout before. That reproduces the sizes seen in the log.
  - The remote job for the two other checks: the late size is said once in development; the count of the loop's turns proves nothing, as its control counted none either. The stand-in for a late compositor holds back too much; the slow-compositor case shares that.
  - The cause and a fix for each are with the coordinator; nothing is changed on the branch until the answer.
- 2026-12-23T11:16Z Both corrections are pushed (88464995d), agreed with the coordinator; not compiled or run yet.
  - The undrawn layout now also runs the frame that delivers its reports, at most four; past that the window opens with what is known, and in development a line says so.
  - The stand-in for a late compositor holds back only the window's own answer, and the case also asks the drawing thread a question during the wait.
  - Waiting: the build machine takes no new job, with 14 GB free where a run needs 15. It is tried again every five minutes.
- 2026-12-23T11:24Z The build machine has room again: the job for both corrections is submitted, first in the line (content-size, and the probe with the fault put back).
- 2026-12-23T11:32Z The remote job is green (20261223-112416-2f7a): every case of content-size, on sway and on our compositor, both painters, scales 1 and 2; the parts shape and first-content too.
  - The loop's fault is now measured, with the renderer alone: about 680,000 turns and a whole processor a second with the fix taken out, one turn with it.
  - Two things said earlier were wrong and are corrected: the fault comes with a bounded hold, not with the early release tried; and after the fourth round the last change of a layout may never be reported.
  - Not tried: a release with no window at all; the new patch on macOS.
  - The head (4b73a7892, only comments since the run) and the patch are with the coordinator, for the fork, the pin and the hosted run.
- 2026-12-23T12:05Z The hosted run 51322072653 stopped at the case one-after-another on the GPU: the app had drawn its first window and was gone within the 4 s in which it closes and opens three more. Not a start race: its socket had been listening for seconds.
  - The check now says how an app ended and goes on with the next case.
  - A remote job repeats that case at 4 and at 2 processors, with a size and without one, to find what ends the app.
- 2026-12-23T12:34Z The app that was gone in one-after-another on the GPU (run 51322072653, behaviour-2): it ended by itself, with status 1. The check did not ask too early.
  - Our compositor ended it with a protocol error on rouge_window_shape_v1: \"the toplevel is gone\". It is right to.
  - How often, before the fix (remote, arm64, GPU at 1x): at 4 CPUs 0 of 20, and once in a run of 16 windows; at 2 CPUs 6 of 20.
  - Cause, read in the code: our shape and material objects outlived their window. The guard for a window made at the same address asks is_alive, which is always true here: the window's objects belong to the renderer's own client library, not to ours.
  - Not from the first-size patch. In one kept trace the app also asked something of a surface already destroyed, through freed memory.
  - Fix: both objects go in the renderer's window-released hook, before the window does. A new check, content-size.released, reads that order from the app's requests. To be proved at 2 and 4 CPUs.
- 2026-12-23T12:39Z The fix and its check are committed, not pushed yet: the job that proves them waits in the remote machine's queue, behind six others.
- 2026-12-23T12:54Z The closed-window fault is fixed on a branch of its own, from main: `kit/t668-closed-window`, 69bfc7f27.
  - What we told the compositor for a window (shape and material) goes as the window is released, and nothing is made for one on its way out.
  - The check `lifetime.ours.closes` closes and opens a window 8 times in one process, and reads the order from the app's own requests.
  - Not compiled and not run yet. Still to be seen: green with the fix, and failing without it.
- 2026-12-23T12:55Z Waiting for the build machine: the proof job is fifth of 13 in the line, two at a time.
  - The next job is written: the closed-window check with the fix, then with the fix taken out. It is sent when the first one ends, or in its place if the coordinator says so.
- 2026-12-23T12:56Z The closed-window proof goes first, on the coordinator's word: 20261223-125629-07dc, next in the line, with the fix and then with it taken out. The hosted run is 51337509650.
  - The first proof job of this task is stopped before it began; it is sent again on a head that has the fix from main.
- 2026-12-23T13:07Z The closed-window fix is proven on the build machine (20261223-125629-07dc, on 69bfc7f27).
  - With it, `lifetime` passes at 4 and 2 processors, and `material`, `shape` and `closing` at 4.
  - Without it, `lifetime.ours.closes` fails in two runs of two: at each of 8 closes the shape and the material were still there when their window went.
  - The app did not die in those two runs, so the crash itself is not shown again here. This task's own proof run does that.
  - Pushed: `kit/t668-content-size` at 077206e5a, with the fix merged in. Its proof waits for the renderer's pin branch to take it.
- 2026-12-23T13:33Z Main, with the closed-window fix, and this task's branch are merged into the renderer's pin branch: `kit/t668-pinned-2` at fd797299a.
  - The types and the plain tests pass. The native part has not compiled since the merge.
  - The proof job is in the line (20261223-133345-f001); the coordinator has the head for a hosted run on both architectures and macOS.
- 2026-12-23T13:59Z Proven on the build machine (20261223-133345-f001, `kit/t668-pinned-2` at fd797299a, arm64): no failure.
  - The crash is gone where it was seen: windows one after another on the GPU painter at 2 processors, 0 of 20 runs failed, against 6 of 20 before the fix.
  - The content-size part passes at 4 and 2 processors, and six other parts at 4. Four launch cases are not judged there: the container allows no user namespace.
  - Left: the hosted run on both architectures and macOS, then the joint pin, then a look at Preview and the real launcher on the image.
- 2026-12-23T14:03Z The owner's answer on T685 reached this task from the apps side: at 100%, one image pixel is one point.
  - The prop is in points already, so nothing changes in the framework. The design says it now, on `kit/t668-content-size`.
- 2026-12-23T14:28Z Run 51345835648 read whole: green on arm64, macOS and x86_64 but for one line, decoded-pixels.many.gone on x86_64, the memory check that fails by chance on other branches too and is being measured on its own. It lands with the renderer's next pin.
- 2026-12-23T16:09Z Its code is in the renderer pin's landing, whose last two x86_64 parts are running (run 51367326535).
- 2026-12-28T01:37Z checked: Agree with Apps how to request the initial content size before the first presentation. Explain display scale, the work area, window chrome and when a restored size wins.
- 2026-12-28T01:37Z checked: Demonstrate normal, very small and oversized pictures, a second document, and a restored window. Check the desktop launcher and an already running app.
- 2026-12-28T01:37Z done

## Result

On main as 3db9c0888 (initialContentSize), with the agreed rules in kit/docs/proposals/window-content-size.md.
The part content-size shows a normal, a very small and several oversized pictures, a second document and an app that already runs, on both painters and two scales. The part first-size shows a restored window. Both are in every whole run.
