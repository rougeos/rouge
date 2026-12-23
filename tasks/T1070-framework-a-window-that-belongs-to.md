---
id: T1070
title: Framework — a window that belongs to another program's window, for the file dialogs
status: in-progress
owner: t641-rename
area: kit
created: 2026-12-23
updated: 2026-12-23T22:54Z
---

## Goal

Files shows the Open and Save dialogs of other apps (T659, D508). Each is a window of its own in Files' process, and belongs to the window of the app that asked.

The compositor's half is T664. The request that Files gets already names the asking window and says whether it is to be held (T935). What is missing is the way for an app of ours to say it of a window: a window that belongs to another program's window.

A store app cannot open or save any file until these dialogs are there (tried on 2026-12-23, T935), so this goes ahead of other framework work.

## Done when

- [ ] A <Window> takes the request's parent and isModal; written in the page on several windows, with what happens without a parent, with one that is gone, and where the desktop has no such protocol
- [ ] Under our compositor: the dialog stands over the asking window, holds it when it is modal, and lets go when it closes, is taken away by its app, or its app ends; each seen to fail without its line
- [ ] An example as Files will write it: a wide window with a list and a Quick Look panel, the focus in it at the start; Escape closes the panel first, and only the next one cancels the dialog
- [ ] Two dialogs for two apps at once, an open window of the same app unchanged; the apps' coordinator told, with the entry in changes.md

## Log

- 2026-12-23T21:46Z started
- 2026-12-23T21:51Z Read: the renderer already opens a window over another program's and as modal, before the first picture, and says how it went. It cannot change either on a window that exists.
  - That is needed for the app's own window, which is made before the app's code runs, and for letting go while the app is stuck. It is one small patch.
  - The section "A dialog over another program's window" is written (section 9 of the page on several windows, branch kit/t1070-window-parent, cda61688b) and sent to the coordinator. The patch is next, as a trial.
- 2026-12-23T21:54Z The renderer's part is written as a proposed patch (kit/patches/rune/proposed/transient-parent-at-run-time.patch, 111 lines in 10 files of the renderer, on its branch work/pin-g): one call that gives a window that is there a parent and the modal mark, or takes them away, ahead of an open or a release sent with it. With the same parent only the mark changes. Its first compile runs on a hosted runner (gh-51447128931).
- 2026-12-23T22:00Z The page is accepted by the coordinator (section 9 of kit/docs/proposals/several-windows.md); the clause on the keyboard in file-dialogs.md now names rule 4 of the compositor's page. Written, not compiled yet: the two fields through the core, the React client and the drawing side; the mark taken off after 3 s without an answer; the check window-parent (a small Wayland client asks, our compositor says what is over what). The renderer's patch is still in its first compile.
- 2026-12-23T22:00Z The proposed renderer patch compiles, with the framework unchanged on it (hosted arm64, gh-51447128931: the module in 276 s). Second job started, gh-51448243671 at ef8973bd7: types, plain tests, the framework's part, and window-parent under our compositor from the dialogs' branch.
- 2026-12-23T22:08Z Second job (gh-51448243671 at ef8973bd7): the native module and the compositor compile (178 s and 54 s), types ok; window-parent failed as expected, since the two fields did not reach the wire (found by the plain test, repaired in 494823c56); the interface's list has one line to correct. Third job started, gh-51449778397, with the example asked over the bus as Files is.
- 2026-12-23T22:23Z Third job (gh-51449778397 at 494823c56), window-parent on the CPU painter, all green: the parent and the mark are asked for before the window's first picture; the mark comes and goes; a stuck app lets go after 3.03 s and holds again as it answers (6.01 s); another parent; the next window belongs to nobody and the one after to the first again. serveFileRequests 20 of 20, types ok.
  - On the GPU painter the first check passed and the next press was refused for 2 s (the window had not drawn yet): measured in the next job, with and without a parent, before the check is called right. The same job then takes one line away at a time.
- 2026-12-23T22:34Z Fourth job (gh-51452527364 at c98d65a95): 19 of 23 checks of window-parent pass, on both painters: the dialog's app killed, the window that asked closed, a parent that is gone, an X11 one, one that cannot be read, a desktop without the protocol, two apps' dialogs at once.
  - Four fail. Two causes:
  - The check's own: it left two windows open whose titles it used again. Repaired.
  - A fault of ours, found by the example: in a window with a Cancel button one Escape closed the Quick Look panel and canceled the dialog, as the button took the key before the app's shortcuts. The panel now hears Escape itself, before what is under it and after a menu or a dialog over it (5ce9291b5; overlay.rs, quickLook.tsx).
  - The press refused on the GPU painter: it took up to 1.25 s without a parent and 0.15 s with one, so it is not the parent's doing; the check now waits until the window has drawn.
  - Two jobs run at 5ce9291b5: the whole check with quick-look and dialogs (gh-51454448190), and one line taken away at a time (gh-51454462703).
- 2026-12-23T22:44Z The whole part was run cold at 5ce9291b5 (job gh-51454448190): 21 of 23 checks pass, on both painters, with the portal's question to a stuck app now among them.
  - The two that fail are the example's. In one the window did right and the check compared the wrong word. In the other a second dialog did not take Return.
  - Read from the compositor's source, not proven yet: it takes two plain keys within a second for typing, Escape among them and in whichever window, so a dialog asked for at once after two Escapes opens without the keyboard. The check now waits that second and tells who has the keyboard; the next job runs it without the wait too.
  - Escape has a check of its own in the part quick-look: the panel, then Cancel; a menu and a dialog over the panel before it. A panel dismissed twice before it is drawn again now says so once, with a plain test seen to fail without it.
  - The branch is merged with kit/t820-ground locally, one conflict in the patches' README. It is pushed when the job with the breaks (gh-51454462703) is read.
- 2026-12-23T22:54Z The six breaks in the renderer's half are seen to fail (job gh-51454462703, at 5ce9291b5), each at the checks meant for it:
  - the parent not given; given 200 ms after the first frame; no letting go after 3 s; no hold again after it; the portal's question not counted; nothing said in the log.
  - The branch is pushed on the moved base, kit/t1070-window-parent b3f70d339. Job gh-51457878021 runs the whole part there, its neighbors (quick-look, dialogs, dialog-height, focus-dismiss) and the breaks in what an app writes.
  - The port onto T820's second step (0d459b601) is written and not compiled: each window its own parent, and a launch that takes no dialog for the app's window. It has the check for two dialogs beside an ordinary window of the same app. It runs when that step's own checks are green.
