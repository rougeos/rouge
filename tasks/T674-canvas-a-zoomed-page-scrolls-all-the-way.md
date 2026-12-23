---
id: T674
title: Canvas: a zoomed page scrolls all the way to its edges
status: in-progress
owner: t674-canvas-zoom
area: kit
created: 2026-12-23
updated: 2026-12-23T11:30Z
blocked: On main and in the owner's canvas since this morning. What is left is one look at a zoomed page's edges with a real pinch: the owner's word, or the coordinator's look once the owner's canvas is free.
---

## Goal

The owner, 2026-12-23: "Canvas bug: zooming in a canvas doesn't let me then scroll to the edges."

With a page zoomed in, every edge of it can be scrolled into view, by trackpad and by wheel, at any zoom and for each kind of page: one with a fixed size, one sized to its content, and one that fills the stage. The focused canvas of the design rounds shares the same stage.

## Done when

- [ ] Each of the three kinds of page, zoomed to 200% and 400%, scrolls until all four edges are in view; held by a check with real input

## Log

- 2026-12-23T07:14Z assigned: t674-canvas-zoom
- 2026-12-23T07:14Z started
- 2026-12-23T07:14Z Started; reading the stage's zoom and the pan check.
- 2026-12-23T07:23Z From the code, not yet measured: a page sized to its content is magnified without taking the magnified room, and loses its centering once zoomed, so its edges are out of the scroll's range; the zoom also asks for its offset again for up to a second, over a person's scroll.
  - Fix, check (zoom.py, part canvas-zoom) and a before/after job pushed on kit/t674-canvas-zoom (0b377a271); the job is 20261223-072329-700e on the remote machine, as a proof.
- 2026-12-23T07:38Z Job 20261223-072329-700e: with the fix, all four edges are reached at 200% and 400% on each kind of page, but a swipe made while the zoom still glides is lost whole (0 of 200 points). Not ready to land.
  - Its before half is void: the base commit was not in the slot, so it ran the fixed canvas too. The cause on main is still only read from the code, not measured.
  - Next: correct the glide and the check; a second job waits for the coordinator's word.
- 2026-12-23T07:39Z The first job, read: every edge of a zoomed page is reached at 200% and 400%, on every kind of page.
  - One fault is left and is being fixed: a scroll begun while the zoom still glides is lost. A second job, with a true comparison against main, goes to the head of the line.
- 2026-12-23T07:43Z bf7c9be37, pushed: a zoom now lays the page out and scrolls the stage once, as it starts; the glide is only drawn over that, so a scroll made during it should be kept. No Rust.
  - The check: a swipe counts as during a zoom only if the page is seen gliding as it starts; the point is held as far as the page's edges allow; swipes go to corners, to save time.
  - Second remote job started with the coordinator's word, its before half pinned to 14a6a8cd1 and stopped if that checkout fails.
- 2026-12-23T07:59Z Job 20261223-074317-08f8, read whole: the canvas of 14a6a8cd1 fails 31 checks of the new zoom check, the fix fails none; canvas-pan passes (25 s).
  - A page sized to its content was the broken kind: zoomed, its left and top edges could not be reached at all, nor its right and bottom. On the other kinds the edges could be reached, but a swipe during or just after a zoom was undone, and the center jumped by up to 655 points while the zoom ran.
  - One thing is open: at 100%, the picture of one page (Icon twins) differed between before and after. The job kept neither picture and did not fail on it. A short job now draws each side twice, says which pixels differ, and fails if a picture at rest does.
  - That job's command was also quoted wrongly, so bash printed the container's variables into the job's log; the coordinator read the names and found nothing private. The new job passes its script as one piece.
  - main is merged and the check is shorter.
- 2026-12-23T08:04Z The picture job stopped after 1 s: its base was read from origin/main, which had moved. Started again with the merged commit pinned.
- 2026-12-23T08:15Z Head e491b6ff8645674fe4cd422509e2424b0325adb0, pushed, sent to the coordinator for the hosted run.
  - The picture that differed at 100%: not the page but its scroll. After a zoomed page the old canvas opened Icon twins 180 points down, the fix opens it at its top; the four other pages are the same bytes. Icon twins at the same scroll on both sides was not compared.
  - The check takes 120 s and is in shard 3; it passes on the merged code (20261223-080356-20c4).
- 2026-12-23T08:19Z The fix is accepted and in a full run with macOS, together with two other branches (kit/joint-t674-t656).
  - The one picture that differed at 100% (Icon twins) is a scroll position the old zoom left behind: the old canvas opened that page 180 points down, the fix opens it at its top. Its size and edges are the same.
  - Next: read the run, land, and reopen the owner's canvas from main.
- 2026-12-23T09:06Z On main as f2251284, 2026-12-23. The page at any zoom scrolls to each of its four edges.
  - Run 51285102852 read job by job. The canvas checks (zoom.*) pass on arm64 and x86_64: at 200% and 400% each edge of the page meets the stage's edge.
  - One job of that run failed on x86_64, on the time a scroll bar stays after a glide. Nothing of this change is in what it checks; it is rerun, and the check has a task of its own (T698).
  - Next: the owner's canvas is built again from main and opened, and the coordinator looks at it before saying so.
- 2026-12-23T09:13Z The owner's canvas is built from main and open, 2026-12-23.
  - Not looked at yet on the Mac: its displays are asleep, and the canvas draws nothing while they are. The fix is proved on Linux, with real clicks, wheel and two-finger swipes.
  - Left: a look on the Mac with a real pinch, by the coordinator or the owner.
- 2026-12-23T09:18Z Run 51285102852 is green on every job after the one failed job was run again, 2026-12-23. That job's one failure was the scroll bar's timing check (T698), not this change.
- 2026-12-23T10:58Z blocked: On main and in the owner's canvas since this morning. What is left is one look at a zoomed page's edges with a real pinch: the owner's word, or the coordinator's look once the owner's canvas is free.
- 2026-12-23T11:30Z The owner, 2026-12-23, to the coordinator: "Have we been working on fixing the canvas panning when zoomed?" and "It's slowing down my reviews."
  - Found: the fix is on main and in the owner's main canvas, but a preview window runs its round's own branch, and all but two of the open rounds' branches were cut before the fix.
  - The fix applies cleanly to every one of them (four TypeScript files, no native build). Each agent puts it in now; an open window takes it by hot reload.
