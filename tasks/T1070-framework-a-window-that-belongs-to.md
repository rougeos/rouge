---
id: T1070
title: Framework — a window that belongs to another program's window, for the file dialogs
status: done
owner: t641-rename
area: kit
created: 2026-12-23
updated: 2026-12-24T05:05Z
---

## Goal

Files shows the Open and Save dialogs of other apps (T659, D508). Each is a window of its own in Files' process, and belongs to the window of the app that asked.

The compositor's half is T664. The request that Files gets already names the asking window and says whether it is to be held (T935). What is missing is the way for an app of ours to say it of a window: a window that belongs to another program's window.

A store app cannot open or save any file until these dialogs are there (tried on 2026-12-23, T935), so this goes ahead of other framework work.

## Done when

- [x] A <Window> takes the request's parent and isModal; written in the page on several windows, with what happens without a parent, with one that is gone, and where the desktop has no such protocol
- [x] Under our compositor: the dialog stands over the asking window, holds it when it is modal, and lets go when it closes, is taken away by its app, or its app ends; each seen to fail without its line
- [x] An example as Files will write it: a wide window with a list and a Quick Look panel, the focus in it at the start; Escape closes the panel first, and only the next one cancels the dialog
- [x] Two dialogs for two apps at once, an open window of the same app unchanged; the apps' coordinator told, with the entry in changes.md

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
- 2026-12-23T22:59Z The coordinator lands this after T820's first step, in the sixth joint tree, with a new pin that has the renderer patch. The patch is sent, unchanged since 14a19c26d.
  - Job gh-51458707515 asks what no job has: does it compile for a Mac (types only) and on x86_64, and does the whole part pass there.
- 2026-12-23T23:09Z Both jobs at b3f70d339 are read.
  - arm64 (gh-51457878021): window-parent 23 of 23 on both painters, 44 s with its session; quick-look, dialogs, dialog-height and focus-dismiss 77 of 77; plain tests 254 of 254. Five breaks in what an app writes are each seen to fail.
  - x86_64 (gh-51458707515): the module compiles with the renderer patch and window-parent passes 23 of 23. The patched crate type-checks for a Mac; kit's own module there is not shown yet.
  - The cause of the second dialog without the keyboard is shown: asked for within a second of two Escapes, it opens without it (the run without the wait: has_the_keyboard false). The compositor counts Escape, and keys pressed in another window, as typing. T664's agent is told.
  - One break was not caught: a dialog over Quick Look with its Cancel button deaf to Escape, because a dialog hears Escape in a second way as well. Two better ones are written, for a dialog and for a menu, and run with the new pin.
  - The coordinator pushes the renderer's commit; then the pin moves on this branch and one hosted build runs on it.
- 2026-12-23T23:11Z The renderer's commit is on the fork, 5a8a5e42, tag pin-2026-12-23h. The branch has that pin: kit/t1070-window-parent a082d8445, with main merged and the time of the part in the page on CI.
  - Job gh-51460732003 builds it as it is to land, nothing patched and the lock file kept, and runs the whole part, its neighbors, first-content, content-size and launches, and the two better breaks of Escape's order. When it is read, the head goes to the coordinator for the sixth joint tree.
- 2026-12-23T23:31Z checked: A <Window> takes the request's parent and isModal; written in the page on several windows, with what happens without a parent, with one that is gone, and where the desktop has no such protocol
- 2026-12-23T23:31Z checked: An example as Files will write it: a wide window with a list and a Quick Look panel, the focus in it at the start; Escape closes the panel first, and only the next one cancels the dialog
- 2026-12-23T23:31Z The build on the real pin is read: job gh-51460732003 at a082d8445, arm64, nothing patched, the lock file kept.
  - Behaviour: window-parent, quick-look, dialogs, focus-dismiss, first-content, content-size and launches, 366 pass, 0 fail, 4 not judged (launches: that runner's kernel refuses a namespace). kit-core's own tests, the types and 254 plain tests pass.
  - The order of Escape is seen to fail both ways now: a dialog and a menu over Quick Look that leave Escape to the panel.
  - The head for the sixth joint tree is 2fdeed4f4: the same, with a comment beside the check's wait. Main has nothing new under kit/ or desktop/ since the merge.
  - Left open on the second item: the letting go when a dialog closes or its app ends passes, but was not seen to fail, as no line of the framework does it; the compositor does.
  - Left open on the fourth: an open window of the same app beside two dialogs. The check is written on T820's second step and has not run.
- 2026-12-23T23:55Z 2a is green (kit/t820-several 53ffd6b78). By the coordinator's order the next step is a branch of its own on the sixth joint tree, kit/t820-on-f: 2a as one commit with each window's own parent, then the check for a second window.
- 2026-12-23T23:59Z kit/t820-on-f is pushed (140fccef0): step 2a of T820 with each window's own parent on the sixth tree, then the wider check.
  - The check now has an ordinary window and two dialogs of one app: each dialog's parent and mark before its first picture, the mark of one changed alone, both let go while the app is stuck, one closed alone, and a launch that passes over them.
  - The wait of a second between two Escapes is gone, as the compositor counts Escape as a command now (T972).
  - Hosted job gh-51468573682 compiles it and runs its parts.
- 2026-12-24T00:26Z The sixth tree's run was red in window-parent once (GPU painter). The check took a dialog on its way out for the next one: its parent is let go a frame before it closes.
  - The check's repair is 7da40353c on kit/t1070-check-on-f; gh-51472958297 runs it 20 times beside 20 of the old one.
  - kit/t820-on-f (140fccef0) compiled in gh-51468573682: core and backend tests, several-windows 53, dialogs, launches, closing, lifetime, overlay-surfaces, shell-menus, first-content and content-size pass. One line of window-parent failed, the launch beside a dialog, by the check's own fault.
- 2026-12-24T00:44Z gh-51472958297, the sixth tree with the GPU painter: the old check is red in 1 of 20 with the run's own error, the repaired one in 0 of 20; the whole part passes 23 of 23.
  - No picture was drawn between letting go and closing in 40 rounds, so the new check of that on kit/t820-on-f counted the wrong thing. It is to read the order in which the parent and the window go.
- 2026-12-24T00:54Z kit/t820-on-f is green at b9a3c246a and sent to the coordinator for the seventh tree.
  - window-parent 31 of 31 with a second and a third window of one app (gh-51473229729), several-windows and launches 246, and 40 rounds with the GPU painter without a red one.
  - Five breaks, each caught by its own check (gh-51473251658).
  - Left: a better measure for the check that a closing dialog keeps its parent.
- 2026-12-24T01:01Z A correction: a closing dialog does not keep its parent to its end on kit/t820-on-f either. The renderer lets go of the parent just before it destroys the window: 0.1 ms with the CPU painter, up to 2.7 ms with the GPU one (gh-51477303176).
  - The compositor cannot let such a window leave as a dialog, which T1116 needs. Next: a small patch of the renderer for the pin after h, and a check of the order.
- 2026-12-24T01:04Z The renderer's change is written: nine lines, a closing dialog is unmapped before its parent is let go. It is a proposed patch on kit/t1070-leaves, cut from the seventh tree, with a check of the order.
  - Changing the order in which the two are dropped would not have helped: the window is destroyed on the loop's next pass.
  - gh-51478932893 builds it without the patch and with it, and runs the parts that open and close windows.
- 2026-12-24T01:07Z The seventh tree had a red plain test from my head: severalWindows.tsx had its props outside their section. Repaired in 9a152f572 on kit/t820-g0-sections, a commit by itself. I had not run component-structure before I sent the head.
- 2026-12-24T01:09Z The seventh tree at 9afc139f0 did not compile: T760's popup_exit.rs uses a constant that several windows had taken away. Repaired in 0e63cd340 on kit/t820-g0-sections and sent to the coordinator.
  - gh-51479750640 compiles it, then runs the renderer's patch for a closing dialog on top.
- 2026-12-24T01:21Z On today's pin the new check fails on both painters, both windows (gh-51479750640): a closing dialog is still on the screen as its parent goes. The patch did not compile there, an import was missing; it is repaired.
  - kit/t1070-leaves stands on the coordinator's newest head (cce66ee2b) and differs from it by the patch, its note, the check and the part's time. gh-51481543624 runs it.
  - The part takes 71 s now, and 59 s on the same machine without the app of several windows.
- 2026-12-24T01:48Z The renderer's patch is final: a dialog leaves the screen while it still has its parent. Hosted job gh-51481543624, arm64, with the patch on the pin as it is today.
  - The check leaves-as-a-dialog passes on both painters. Without the patch it fails on both (gh-51479750640).
  - window-parent: 31 of 31. Closed 20 times more with the GPU painter: none red.
  - several-windows, launches, closing and lifetime: 353 pass, none fails, 4 unjudged (the runner's kernel). dialogs, quick-look, first-content and content-size: 136 pass.
  - The check fails on a pin without the patch, so the branch lands only together with the pin that has it.
  - Not shown: x86_64.
- 2026-12-24T01:55Z checked: Two dialogs for two apps at once, an open window of the same app unchanged; the apps' coordinator told, with the entry in changes.md
- 2026-12-24T01:58Z Item 4 is ticked, on the coordinator's word. My part is done: the patch waits for the next pin, the branch kit/t1070-leaves lands in the same commit. The renderer's scratch copy is removed.
- 2026-12-24T02:26Z checked: Under our compositor: the dialog stands over the asking window, holds it when it is modal, and lets go when it closes, is taken away by its app, or its app ends; each seen to fail without its line
- 2026-12-24T02:26Z On main in fc011304b): a window over another app's window, for the file dialogs. The dialog's hold and its letting go are the compositor's, checked there. Left: two dialogs for two apps at once, which needs T820's next step.
- 2026-12-24T04:09Z blocked: Waits for the kit coordinator: the renderer's patch goes into the next pin, and kit/t1070-leaves lands in the same commit. Nothing is left to do for the agent.
- 2026-12-24T05:05Z On main in b3f435226, all four items; kit run 51506102329 and desktop run 51506106486, read job by job (Linux on both processors, macOS). It closes when Files has served one dialog with it (T659).
- 2026-12-24T05:05Z done

## Result

On main in b3f435226; kit run 51506102329 and desktop run 51506106486, read job by job (Linux on both processors, macOS). Files' own use of it is T659.
