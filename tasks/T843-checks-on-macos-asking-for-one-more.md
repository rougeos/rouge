---
id: T843
title: Checks: on macOS, asking for one more frame sometimes gets none
status: done
owner: t674-canvas-zoom
area: kit
created: 2026-12-23
updated: 2026-12-30T11:05Z
---

## Goal

The inspect request `present` draws one more frame, even with nothing changed, and answers once it is on screen (kit/docs/backend.md; T173). Checks ask for it before they take a picture.

On the workflow's macOS runner it once answered "no frame was shown within 10 s".

Measured in run 51343786880, in T779's check, which then asked for a frame after every press:

- Two presses that moved a strip got their frame, and so did the two after them, which changed nothing.
- The next one moved the strip and got its frame.
- The one after that changed nothing, and got none in 10 s. The check stopped there.

So it is not that macOS never draws when nothing changed. The cause is not known: seen once, in one run.

T779's check no longer uses the request. Any other macOS check that does, or that takes a picture through it, can meet this.

To be taken after T779.

## Done when

- [x] It is known why the request got no frame, from a macOS run that shows it
- [x] On macOS the request answers with a frame each time, many times in a row with nothing changed, or says at once why it cannot; or backend.md says what it promises there
- [x] A check in the workflow's macOS job holds it

## Log

- 2026-12-23T14:34Z started
- 2026-12-23T14:49Z On it again. Read so far, not proven: on macOS the renderer answers the request when the system confirms the frame's drawable, and that wait has no end. So two causes are possible: no frame was drawn, or one was drawn and its confirmation never came. The next macOS run records each frame's outcome to tell them apart.
- 2026-12-23T14:52Z The runner draws on the CPU (kit/docs/ci.md), so the wait on a Metal drawable that I had read is not the path that failed. Reading the CPU path.
- 2026-12-23T14:53Z A macOS check, and a request with no answer now says what the window's frames came to. On kit/t843-mac-present; one hosted run with the macOS job is started.
  - Found in the renderer's source: its software painter's window on macOS leaves these requests unanswered by a constant (RECORD_AFTER_PRESENTED = false), and the runner's window falls back to that painter in the flick check. It does not explain yet why most requests were answered, so the check asks both painters.
- 2026-12-23T15:16Z Measured on the hosted macOS runner (run 51361559805, macOS job): two faults, not one.
  - Software painter forced: 0 of 9 requests answered. Each was drawn (frame named), none confirmed, and the window drew 62 to 123 more frames in the 3 s waited. In the renderer's source the macOS software painter is set not to record such requests, and a pending one keeps the window drawing.
  - What the renderer chooses (GPU): 38 answered, 8 not. All 38 say 'discarded': this runner never gives a frame a time on screen. Most answers seen take 1 to 2 s. The 8 were drawn too; the system's confirmation did not come within 3 s.
  - So frames are not missing: the word that they were shown is. Asked the coordinator how to fix each; no renderer patch written.
- 2026-12-23T15:16Z Correction to the entry before: the check keeps only the fastest and slowest answer of each group, so 'most take 1 to 2 s' was not shown. The answers ranged from 0.16 to 2.04 s.
- 2026-12-23T15:19Z Approved by the coordinator: a renderer patch, and 'sent' after 3 s in present.rs. Both written (dec8e781d), neither compiled.
  - The patch is one method more than the constant: the macOS software painter draws hidden windows too, and those frames must not be answered as shown.
  - The check also holds a still window to 0 frames in 3 s.
  - Next: a run without the patch (compile, and the 'before'), then one with it.
- 2026-12-23T15:20Z Run without the renderer patch started on dec8e781d (macOS included), replacing 51361559805 with the coordinator's yes. The software painter's part should fail in it: that is the 'before'.
- 2026-12-23T15:45Z Run 51367195034 on dec8e781d, without the renderer patch: the 'before'. All of arm64 passed; macOS failed where it should.
  - GPU painter: 0 frames in 3 s at rest; 48 of 48 requests answered (43 discarded, 5 'sent' after 3 s).
  - Software painter: 121 frames in 3 s with no request of the check's pending. 36 of 36 answered, every one only at the 3 s limit.
  - There the window is never idle (the inspect request 'idle' times out after 5 s) and the app's own first-frame line never comes.
  - The check ended early on that idle error, without a FAIL line for its last two parts. Fixed locally; to be proven by the run with the patch.
- 2026-12-23T16:10Z Run 51367195034 has ended: x86_64 passed whole too; the one failure is the software painter's still window on macOS, the 'before'. The check's fix is pushed (73f2a0364), no run started: the next is the one with the renderer patch, at the coordinator's call.
- 2026-12-23T16:19Z Merged with main 46d500b7d: e686f7432, pushed, not compiled yet. The patch applies to 432b3e09 unchanged. Waits for the coordinator's run on the new pin.
- 2026-12-23T16:44Z The renderer's next version is on the fork (in-pin-e), this change first of its seven commits. This branch is merged with main once the coordinator names tonight's commit; the run after the change follows in the joint tree.
- 2026-12-23T16:53Z Merged with main's 829a6291c and pushed (4966e83b7), for the joint tree with the renderer's next version. Not compiled since the merge.
- 2026-12-23T17:43Z The macOS job of the joint tree showed a fault of the patch: a frame in which nothing changed hands nothing to the layer, so what waited on it was not answered until the next change, and the window never came to rest.
  - The follow-up is kit/patches/rune/proposed/macos-cpu-after-presented-unchanged.patch on kit/t843-unchanged-frame: such a frame is sent whole, as on Wayland.
  - Not compiled yet: it is macOS code and needs a commit on the fork and a pin.
- 2026-12-23T18:18Z checked: It is known why the request got no frame, from a macOS run that shows it
- 2026-12-23T18:18Z checked: On macOS the request answers with a frame each time, many times in a row with nothing changed, or says at once why it cannot; or backend.md says what it promises there
- 2026-12-23T18:18Z checked: A check in the workflow's macOS job holds it
- 2026-12-23T18:18Z The macOS job with the follow-up in the pin is green and read (run 51398035679, kit/joint-k2, d6579deaa).
  - Software painter: 48 of 48 requests answered in 1 to 21 ms, nothing left to the 3 s limit, 0 frames in 3 s at rest.
  - The renderer's own choice: 48 of 48 answered, 45 'discarded' and 3 'sent' after 3 s, as this runner's display confirms no frame; backend.md says what the request promises there.
- 2026-12-23T18:31Z done
- 2026-12-30T10:41Z Main's run of the 80th build (52727612253) was red here once, on macOS: the check reached its app between the making of its socket and the first moment it listened, and was refused. The helper of all these checks now waits until the app answers, and says so when the app has ended instead. In Build 81; the red job is run again on main.
- 2026-12-30T11:05Z The macOS job, run again on main (52727612253): green. Every job of main's kit run for the 80th build has passed, on both processors and macOS.

## Result

On main (1b0777649 and the renderer's pin): on macOS a frame asked for once more is always answered, in 1 to 21 ms, 48 of 48. Read in run 51398035679 on arm64 and macOS.
