---
id: T2857
title: Desktop: a press on a window that does not answer asks Wait or Force Quit
status: in-progress
owner: kit-coordinator
area: kit
created: 2026-12-31
updated: 2026-12-31T16:42Z
parent: T662
---

## Goal

A press on a window whose app does not answer brings a message with Wait and Force Quit.

The owner, 2026-12-26, on T662: "The message on click of a stuck app: yes."

The design is drawn in T662's preview. The compositor already knows that the window does not answer and draws the spinner over it; a press there only writes a line in the log.

What it needs: the compositor tells the desktop's program of such a press, and the program shows the message over the window. Force Quit goes the way that the dock's does.

## Done when

- [ ] A press on a stuck window brings the message as drawn, one at a time, and never over the locked screen
- [ ] Wait closes it, and it goes by itself when the app answers again or ends
- [ ] Force Quit ends that app only; used by the keyboard alone and heard with the screen reader
- [ ] Each rule has a check that is red without it, on both processors

## Log

- 2026-12-31T07:38Z assigned: t2857-stuck-press
- 2026-12-31T07:42Z started
- 2026-12-31T07:42Z Read the drawing (kit/t662-bar) and the code. Plan: the compositor tells the desktop's program of a click in a stuck window (a drag still moves it), as one of the system's questions; the program draws the approved message, placed over the window. Compositor part is written (branch kit/t2857-stuck-press).
- 2026-12-31T07:54Z Both programs are written and pushed (d68a852ddd). The compositor builds clean (clippy) and its stuck and questions steps pass on arm64. Flow tests of the message pass, each red with its rule taken out. Hosted runs going: the desktop checks and the compositor's faults on arm64 and x86_64.
- 2026-12-31T08:21Z First full run on arm64: the new compositor step and the message's check pass but for one naming case of a program that is no app, now fixed. Looked at the pictures, light and dark: the message stands over the middle of the stuck window. Running: faults on both processors, and the final green runs.
- 2026-12-31T08:40Z Compositor at ca0960ecd0 passes on arm64 and x86_64: clippy, 812 unit tests, and the steps stuck_press, stuck, questions, dock_move and closing on pixman and the graphics path. Waiting for the fault runs and the message's end-to-end check.
- 2026-12-31T09:17Z At 2a1ddaa83f the message's end-to-end check passes on arm64 and x86_64, and goes red with the destructive button as default and with the half second removed. The 12 compositor faults are each red on pixman (both processors) and on the graphics path (arm64); the x86_64 graphics-path run is still going.
- 2026-12-31T09:23Z Done and ready for review at 2a1ddaa83f. All runs ended: the compositor faults are red on x86_64 on the graphics path too. The full kit and desktop workflows have not been run on this branch.
- 2026-12-31T09:23Z Read by the coordinator (2a1ddaa83f), and its picture looked at: the message stands over the stuck window as the owner approved it. One repair before it joins the 86th build: with two copies of an app open, Force Quit in this message ended both; it is to end only the copy whose window does not answer.
- 2026-12-31T09:27Z After review: Force Quit of the message now ends only the copy the window is of, and there are checks for minimize and a left desktop. Head 1795893d29 (joint-85 merged). Running: hosted checks and faults on both processors, and the whole kit (52939534802) and desktop (52939549672) workflows.
- 2026-12-31T10:42Z All runs ended at 1795893d29. Kit (52939534802) and desktop (52939549672) pass whole on both processors, no FAIL; the UNJUDGED and KNOWN lines are not of this change. The 17 compositor faults are each red on both processors, pixman and the graphics path; with the copy rule taken out the two-copies check is red on both.
- 2026-12-31T10:44Z Read by the coordinator and accepted for the 86th build.
- 2026-12-31T11:50Z assigned: kit-coordinator
- 2026-12-31T11:50Z The work is finished and joined with the other pieces of the next desktop build (86). It waits for that build's full runs and its landing; no agent is at work on it.
- 2026-12-31T16:42Z On main in build 86 (77bfc5ef59); its whole runs were green on both processors (desktop 52989870705, kit 52989867073).
  - Left: a real stuck app on an image.
