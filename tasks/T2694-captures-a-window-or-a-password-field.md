---
id: T2694
title: Captures: a window or a password field says that it is hidden
status: done
owner: kit-coordinator
area: kit
created: 2026-12-30
updated: 2026-12-30T15:33Z
parent: T1139
---

## Goal

A window, or a part of one, can say that it stays out of captures. Our own apps say it with a prop, and a password field says it by itself.

This is step 1 of kit/docs/proposals/hidden-from-captures.md, as the owner chose on 2026-12-30: a word of our own now, in the shape of the public proposal.

## Done when

- [x] The compositor keeps the mark for a window or a part of one, from its next frame, menus and dialogs included
- [x] An app of ours sets it with a prop from its first frame, and a password field sets it for itself
- [x] One function of the compositor's answers what a capture shows of a window, so that no later capture can forget the mark; checks seen red

## Log

- 2026-12-30T02:56Z started
- 2026-12-30T03:01Z Read the design, the compositor's protocols and the framework's shape and material code. Plan: rouge_capture_v1 (region and a whole flag in one request, so a password stays covered in a hidden window the person picks), src/capture.rs with one function over the table, the framework in backend-rune/src/capture.rs. No renderer fork change needed.
- 2026-12-30T03:20Z Both halves written and pushed to kit/t2694-hidden-mark, with a compositor step (desktop/compositor/test/steps/captures.py) and a framework part (captures). Compiling: the framework on a hosted runner; the compositor waits for the Mac's build lock (another job has held it for 43 minutes).
- 2026-12-30T03:36Z The compositor builds and its unit tests and clippy pass (desktop run 52671609024); the framework clippy-clean. Took the queued Mac build out of the lock as asked; compiles go to hosted runners. Now a kit run on 56a5cf4e15.
- 2026-12-30T04:07Z Kit run 52675537414 and desktop run 52675537351 on 207fd4cbfc running. Meanwhile the framework part is run with two faults put in (mark not told before the first frame; fields not clipped) to see it red.
- 2026-12-30T04:28Z checked: The compositor keeps the mark for a window or a part of one, from its next frame, menus and dialogs included
- 2026-12-30T04:28Z checked: One function of the compositor's answers what a capture shows of a window, so that no later capture can forget the mark; checks seen red
- 2026-12-30T04:28Z Handover to a fresh agent: head a5b5abe51c on kit/t2694-hidden-mark. Compositor green (desktop run 52675537351), step and unit test seen red with faults. The framework's part is not finished; what is left is in the note, build/handoff-kit/T2694.md.
- 2026-12-30T04:54Z Merged the 79th (head 1960644515). The captures check now judges a popover drawn in its window and one in a surface of its own apart; running both on hosted runners, one with a fault put in.
- 2026-12-30T05:08Z Captures check seen red with a fault (popups not marked): captures.popup and captures.popup.told FAIL, run gh-52683664828. Kit run 52682617923 and desktop run 52682621913 on 1960644515 are going.
- 2026-12-30T06:12Z checked: An app of ours sets it with a prop from its first frame, and a password field sets it for itself
- 2026-12-30T06:12Z Head 1960644515 (the 79th as of 1792e4a614 merged). Desktop run 52682621913 green. Kit run 52682617923 green after one rerun of shard 2: launch-token.bare failed once (seen before on the 70th) and passed on both architectures after. UNJUDGED lines are the ones main has. Not marked: a password field on a web page, anything not ours; nothing on macOS; a mark on a bar or other layer surface is not read yet.
- 2026-12-30T06:12Z Accepted by the coordinator; one last check of the mark is being written, then it goes into a build of the desktop. Not before the 80th.
- 2026-12-30T06:15Z Doing the last check of the mark.
- 2026-12-30T06:48Z The last check of the mark is in and green: head a40cfffc50, desktop run 52694766264 (the portal job passed on a second attempt: one check of apps' links failed the first time, on sources that had passed it in run 52693008174).
- 2026-12-30T15:33Z done

## Result

On main with the desktop's 81st build (c0b80c9d85). It reaches a computer with image 33.
