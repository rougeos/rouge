---
id: T3005
title: File dialogs: one that names no window opens behind the window in use, without the keyboard
status: done
owner: kit-coordinator
area: kit
created: 2027-01-01
updated: 2027-01-01T17:53Z
---

## Goal

On the test PC with image 37, a program asked for a file dialog and named no window of its own. The dialog opened behind the window in use, without the keyboard, and nothing on the screen said that it was there. With a large window in front it cannot be seen at all.

Seen with a program outside the sandbox that has no window, while Zed was in front. Not tried: an app that is in front itself and leaves the name of its window out, as some do. For that one the person has just asked for the dialog, so it should come in front.

How to see it: call OpenFile of the FileChooser portal with an empty parent window and keep the connection open.

## Done when

- [x] A dialog asked for by the app in front comes in front with the keyboard, even when the app names no window
- [ ] A dialog asked for by a program that is not in front does not take the keyboard, and the person can see that it waits
- [x] A check for both

## Log

- 2027-01-01T07:59Z started
- 2027-01-01T07:59Z Read in the code: a Flatpak app that is in front and names no window is already given its window (T2844), so its dialog should come in front. The same is not done for a program outside the sandbox that has its own window. First step: a check that shows both cases under our compositor.
- 2027-01-01T08:24Z Built on kit/t3005-dialog-front: the portal also says which process asked, and the compositor counts that process's own windows if it runs outside a sandbox.
  - On hosted runners (arm64) the compositor's checks pass and fail without the repair. Portal checks running again after two mistakes in the checks themselves.
- 2027-01-01T08:32Z On hosted runners, both processors: the compositor's checks pass and fail without the repair; the portal's new checks the same. One portal step (disks) cannot run in that container. Full desktop and kit runs of head 5038484a97 are going: 53113528661 and 53113531522.
- 2027-01-01T08:47Z Desktop run 53113528661 (arm64) on 5038484a97: all green but compositor part 7, two FAIL lines of the voice step (volume-setup, a missing tool), in code this branch does not touch; seen in no earlier run kept here. Run again with x86_64 as 53115059228.
- 2027-01-01T09:09Z Checks at 5038484a97.
  - Desktop run 53115059228: all jobs green on arm64 and x86_64. The voice step's two FAIL lines of the run before did not come back.
  - Kit run 53113531522: green but behaviour-7, the known password-call fault of the base (T3012). The portal's part with Files' own half passed.
  - Ready for the coordinator. Not landed.
  - When the OS pin moves: the row of rouge_parent_manager_v1 in os/tests/offered-globals goes to version 2, and the compositor and the portal move together.
  - Still open: nothing on the screen shows a dialog that waits behind a large window. That needs a sign, which is a design round.
- 2027-01-01T09:09Z checked: A dialog asked for by the app in front comes in front with the keyboard, even when the app names no window
- 2027-01-01T09:09Z checked: A check for both
- 2027-01-01T09:10Z Read by the coordinator: 5038484a97 on kit/t3005-dialog-front. The dialog of a program outside a sandbox comes in front where the window in use is that program's own, by the compositor's word. The branch's desktop run is green on both processors (53115059228). Two outside readings are going, as for everything that a local program can reach; then it joins build 91.
  - That a person sees a waiting dialog is a task of its own now, for a design round.
- 2027-01-01T09:14Z Both outside readings are judged. One real point of this change is being repaired: a process number can be given to another process later, so a window counts only while its own process is there. The rest was older code or does not apply. Joins build 91 after the repair.
- 2027-01-01T09:16Z Repairs after the outside readings begin: a number used again by another process, and an empty app id.
- 2027-01-01T09:18Z Repaired on kit/t3005-dialog-front (c91eb7a9eb): a program is counted only while its own process runs, at both ends; an empty id matches nothing; programs with no id each have their own allowance of requests. Hosted checks running on both processors.
- 2027-01-01T09:49Z Hosted checks of c91eb7a9eb pass on both processors (compositor and portal), and the new checks fail without each repair. The whole desktop run 53120645397 is going.
- 2027-01-01T10:00Z Whole desktop run 53120645397 on c91eb7a9eb: every job green on arm64 and x86_64, no FAIL line. Ready for the coordinator. Not landed.
- 2027-01-01T10:00Z Read by the coordinator: c91eb7a9eb on kit/t3005-dialog-front is good and joins build 91. The desktop run 53120645397 is green in every job on both processors.
  - What is left is a look on an image that has it: a program that names no window opens a file dialog, and it comes in front of that program's window. With the landing, OS moves one version number in its table of what the compositor offers.
- 2027-01-01T10:58Z assigned: kit-coordinator
- 2027-01-01T13:10Z On main with desktop 91 (761176395b). Left: seen once on an installed system, with image 41
- 2027-01-01T14:50Z On main since desktop 91. Nobody works on it now: it waits for image 41, to be seen once there, and is then closed
- 2027-01-01T14:50Z assigned: kit-coordinator
- 2027-01-01T15:36Z Seen on image 41, x86_64 hosted (run 53157970333): the dialog of an app not in front does not take the keyboard and is marked as asking for attention in the compositor, but nothing on screen shows it: neither the dock nor the bar draws a window's attention (no such code in shell-dock). The done-when on seeing that it waits is not met; with the front window over it the dialog is invisible.
- 2027-01-01T16:33Z Seen on image 41: the dialog of a program that is not in front does not take the keyboard. That nothing on the screen says that it waits is a task of its own: T3077
- 2027-01-01T16:33Z done
- 2027-01-01T17:53Z Image 42, x86_64 hosted (run 53174756811): a dialog of VS Code, or of a program with no window, raised while Settings is in front does not take the keyboard and is marked for attention; a press on VS Code in the dock brings its dialog.

## Result

On an installed system the dialog comes in front for the app in front, and does not take the keyboard for another. The sign that a dialog waits behind a window is not there yet: T3077, a design round with the owner.
