---
id: T1198
title: Open a file after a delayed check without taking focus from a later press
status: done
owner: t1191-launch-token
area: kit
created: 2026-12-24
updated: 2026-12-24T07:44Z
parent: T1191
---

## Goal

Files T1195 has a small example. A person asks to open a displayed picture. Files waits for the file identity to match, then calls openFile. If the person types in another Files window in between, T1191 takes that later key as the request to open the picture.

The existing row invocation also waits for layout so that it cannot open an obsolete row. Ordinary layouts beat the next marker in the trial. A deliberately delayed commit did not. The Quick Look Open control is still a design question in T650.

Agree on a public way to open a checked document without taking focus from an unrelated later action. Keep the normal direct calls simple. T1195 has the recording boundary and reproduction.

## Done when

- [x] Show how Files should retain the initiating action or forgo foreground activation after the wait. Verify the documented behavior with a later key in the same app, a change of window and a normal immediate request.
- [x] Tell Apps what it can use for Open and Open With. Leave file identity checks and the choice of Quick Look controls in Files.

## Log

- 2026-12-24T04:08Z assigned: t1191-launch-token
- 2026-12-24T05:02Z Ten lines of design sent to the Kit coordinator (not started). Checked in activation.rs: a token asked for an older press opens nothing, so a kept press behaves as wanted without new compositor or renderer work.
- 2026-12-24T05:06Z started
- 2026-12-24T05:07Z Built as designed, with coordinator's three points, on kit/t1198-take-press (cccad8c90, on 41a9eb11d). Point 8, read in start.rs: a program kit starts itself is forked twice in a session of its own, so it is nobody's child; the case window-kept-line is in the part to show it. gh-51514920180 compiles and runs it, with two faults.
- 2026-12-24T05:27Z gh-51514920180 (cccad8c90): all green. launch-token passes with the four new cases; an app started as a child by our own launch does not take the keyboard after a later key (window-kept-line, point 8: nothing to change).
  - With the kept press not handed on: window-kept-key, -window, -line and the apps test fail. With a window's press never taken: window-kept fails with every earlier window case.
- 2026-12-24T05:32Z ACCEPTED at cccad8c90, read by the coordinator, code and job (gh-51514920180): the four new cases pass as built, and each deliberate fault fails the cases it should. It goes into the next tree after T1191. Not seen yet: macOS and x86_64 (the tree's full run); the limit of 10 seconds is held by the compositor's own unit tests only.
- 2026-12-24T07:44Z checked: Show how Files should retain the initiating action or forgo foreground activation after the wait. Verify the documented behavior with a later key in the same app, a change of window and a normal immediate request.
- 2026-12-24T07:44Z checked: Tell Apps what it can use for Open and Open With. Leave file identity checks and the choice of Quick Look controls in Files.
- 2026-12-24T07:44Z done

## Result

On main in c5352dd98: takePress() keeps a press for a later start; Files uses it since a59edc9e3; kit run 51534947132 and desktop run 51534951840, read job by job.
