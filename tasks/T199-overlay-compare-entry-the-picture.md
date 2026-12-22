---
id: T199
title: Overlay compare entry: the picture changes after the first frame, now and then
status: done
owner: overlays agent
area: kit
created: 2026-12-18
updated: 2026-12-22T00:16Z
parent: T194
---

## Goal

The entry 'Desktop: system change overlay (compare)' sometimes changes after its first frame.

Seen in main's run 50322059254 (on c43eb7b0, arm64 conformance, the only failure of the run): first-frame.entries, 1 bad sample of 3, at 275 ms (frame 3) nearly the whole 1280 by 800 picture differs from the frame before (894,046 pixels, largest difference 231) with nothing reported as animating.

The same check passed for this entry on its branch and in four runs on main before, so it depends on timing.

The owner's rule is that the first frame is the content: find what arrives late in this entry (something measured and then laid out again, a picture or a material that is not ready, a state set in an effect) and make the first frame complete, without weakening the check.

## Done when

- [ ] The cause is named, with the frame that shows it
- [x] The entry's first frame is its content: first-frame.entries passes for it 20 times in a row on a runner, and the other overlay entries with it

## Log

- 2026-12-18T15:42Z started
- 2026-12-18T15:55Z Not reproduced on the remote machine: first_frame.py on the overlay entries (after the desktop's menu entry) 15 times idle and 25 times with every core busy, and on all 16 prototype entries 10 times under load: all passed.
  - Main's failure log says sample 3 of 3 (275 ms, frame 3) differed everywhere from both the entry before and the settled picture.
  - Next: a temporary stage on kit/t199 that runs the check on the prototypes' entries twenty times in the conformance job on a runner, keeping the pictures of any failure.
- 2026-12-18T16:15Z Runner run 50331996699 (bf7d0f7c): the prototypes' first-frame check passed 20 of 20 after the conformance job's own full pass; still not reproduced.
  - Now 20 runs of the desktop's entries with every core busy and 8 of every entry, on a runner, keeping any failure's pictures.
- 2026-12-18T16:52Z Not reproduced in about 190 switches to the overlay entries: remote machine 15 idle + 25 loaded (overlay entries) + 10 loaded (all prototypes) + 6 rounds of a frame-by-frame timeline;
  - runners: 20 (prototypes) in run 50331996699, then 20 with every core busy (desktop entries) and 8 on every entry in run 50335750599, plus each run's own conformance pass;
  - all passed. Finding: in every normal switch to the compare entry (36 measured) the picture differs from the one before only inside the stage, box [313, 7, 1280, 800] (624,195 pixels), and the first sample that differs already equals the settled picture.
  - Main's failing sample differed from the settled picture from [0, 0] across the whole window (894,046 pixels, about 270,000 more), i.e. in the sidebar and the window's top edge too, which the entry cannot draw into (the stage clips).
  - So that frame was a whole-window transient, not the entry's content arriving late; its picture was not kept by the check, so it cannot be named.
  - Temporary stages removed (branch has no change against main). Reporting to the coordinator.
- 2026-12-18T16:52Z Coordinator: read the agent's result.
  - About 190 switches to the overlay entries passed on the remote machine and on runners, and the failing sample on main differed over the whole window (sidebar and top edge included, where no entry can draw), so the entry is not the likely cause;
  - it may be the canvas, the renderer or how the picture is taken. Decision: no change to the entry.
  - The check is to keep the pictures of a failing sample (the frame, the one before, the settled one) where the run's logs artifact picks them up, so the next occurrence shows its cause;
  - the check's verdict is unchanged. The task stays open until an occurrence is read.
- 2026-12-18T16:54Z The first-frame check keeps a failure's pictures (coordinator's choice): frames.watch(keep=True) keeps the bad sample, the one before it and the settled picture;
  - first_frame.py copies the first five bad samples of a run to first-frame-failures/NN-entry/ (bad.png, previous.png, settled.png, sample.json) under the repository's build/ci-logs when it exists (the job's logs artifact), else in the run folder;
  - verdict, thresholds and sampling unchanged; docs/backend.md says where and how.
  - Remote check with a temporary fade-in on one entry: FAIL as expected, the four files written and readable (1280x800 pictures). Now the same forcing on a runner (unmarked push).
- 2026-12-18T17:14Z Forced failure on a runner, run 50343447228 (a32c21f9):
  - conformance failed as forced (first-frame.entries, the A, B and D entry's note fading in), and the job's logs artifact kit-logs-conformance-ARM64 holds first-frame-failures/01-.../bad.png, previous.png,
  - settled.png (1280x800, read: the bad frame shows the note half faded in, previous is the compare entry, settled the note at full ink) and sample.json (entry, entry shown before, sample 1 at 838 ms, frame 1, box [313, 104, 1280, 289], 8,777 pixels, unsettled []).
  - Forcing commit reverted; clean unmarked push made.
- 2026-12-18T17:31Z Clean run 50347082433 on 2de39924: passed. Branch kit/t199 against main: docs/backend.md, tests/lib/first_frame.py, tests/lib/frames.py. Ready for the coordinator.
- 2026-12-18T17:32Z Landed on main as ad98cdbe (run 50347082433 read: arm64 green; the diff read by the coordinator: three files, the verdict untouched).
  - The agent's forced failure on a runner (run 50343447228) left the four files in the logs artifact and they were opened.
  - The task stays open: its cause is still unknown, and the next failure of first-frame.entries on any run is to be read from the artifact kit-logs-conformance-<arch>, folder first-frame-failures.
- 2026-12-18T17:32Z checked: The entry's first frame is its content: first-frame.entries passes for it 20 times in a row on a runner, and the other overlay entries with it
- 2026-12-18T18:10Z The check's change is proven on main's run 50350465579 (on ad98cdbe): passed, both architectures.
- 2026-12-22T00:16Z done

## Result

Closed after the board review of 2026-12-22.
The capture of a failing first frame is on main (ad98cdbe), and its pictures are kept automatically if the failure comes back.
The entry passed 20 times in a row and about 190 switches without the fault, and no run on main has failed on it since.
The cause is not named: the one failure was a whole-window frame and has not come back.
