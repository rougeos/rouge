---
id: T2844
title: File dialogs: one that names no window comes in front when its app is in front
status: done
owner: kit-coordinator
area: kit
created: 2026-12-31
updated: 2026-12-31T10:51Z
parent: T659
---

## Goal

A file dialog comes to the front when the app that asked for it is in front, also when that app does not say which of its windows it is for.

Today such a dialog opens behind the window in front, without the keyboard. The dialog is the Files app's window, so the desktop sees a window of another app that nobody pressed for.

A dialog that an app in the background asks for still opens behind and asks for attention: nothing takes the keyboard from the person.

## Done when

- [x] A dialog for a request with no parent window opens in front, with the keyboard, when the asking app has the keyboard
- [x] Asked for by an app that is not in front, or by a program with no window, it opens behind and asks for attention, as today
- [x] No program can use this to bring a window of its own forward
- [x] Going to the asking app (its window, or its icon in the dock) brings its waiting dialog
- [x] Checks for each of these in the compositor's and the portal's parts
- [x] Landed on main; Apps and OS told

## Log

- 2026-12-31T02:05Z Read in the code only so far, not seen running: an app in front that names no window for its dialog.
  - the first step is a check that shows where such a dialog lands today; the change is built only if it shows the fault
- 2026-12-31T02:15Z Seen on the compositor as it is (hosted run gh-52884046748, pixman): the asking app (Flatpak sandbox) has the keyboard, another program shows a modal dialog with no parent. The dialog lands directly under the asker's window, without the keyboard, marked, and the feed's attention names the dialog's app.
  - The same with a press in the asker a moment before, with the dialog's program started after that press, and with no recent press.
  - The dock reads no attention: of the shell's pieces only the app switcher (a dot) shows it, and the development strip.
- 2026-12-31T02:15Z Seen running (gh-52884046748): an app in front asks for a dialog and names no window, and the dialog opens directly under it, also a moment after a press in it. So the change is needed.
  - the design is agreed: the desktop finds the asking app's own window and gives it as the dialog's; every rule for dialogs that name their window then holds
  - an app that is not in front: its dialog opens over its own window, behind, and comes when the person goes to that app
  - the dock shows no mark for a window that asks for attention; that is a task of its own
- 2026-12-31T03:18Z Built on kit/t2844-dialog-front: the portal asks the compositor for the window (rouge_parent_v1), and the handle is the request's.
  - The dialog step passes with both painters and the portal's step passes (hosted, arm64); each of ten faults put in one at a time makes its step fail (run gh-52890551286).
  - The full desktop run with x86_64 is started.
- 2026-12-31T03:42Z Checks green on both processors at 0fef98f9ac: desktop run 52892768796 (all jobs; x86_64 included), and the portal's tests and parent step on a hosted x86_64 runner (gh-52895151978).
  - Ready for the two outside readings; not merged.
- 2026-12-31T03:42Z checked: A dialog for a request with no parent window opens in front, with the keyboard, when the asking app has the keyboard
- 2026-12-31T03:42Z checked: Asked for by an app that is not in front, or by a program with no window, it opens behind and asks for attention, as today
- 2026-12-31T03:42Z checked: No program can use this to bring a window of its own forward
- 2026-12-31T03:42Z checked: Going to the asking app (its window, or its icon in the dock) brings its waiting dialog
- 2026-12-31T03:42Z checked: Checks for each of these in the compositor's and the portal's parts
- 2026-12-31T03:49Z Both readings are done, and nothing in them stops the way it is built. Some points about how a question ends and which windows count are being repaired, each with its own check. Still aimed at the 84th build
- 2026-12-31T03:54Z Repairs after review, pushed: the question ends with its request and its 250 ms (from the request); 8 at a time; one rule for a window that can be named; no handle in debug output, an empty one is none; the limit at 64 is written down in file-dialogs.md.
  - The row in os/tests/offered-globals is out of the branch (OS adds it with the pin). Merged kit/joint-84. Checks and faults running.
- 2026-12-31T04:23Z All points done at 1fe94dab67: desktop run 52897957300 green on arm64 and x86_64; the portal's tests and parent step on x86_64 too (gh-52900083678).
  - Each repair's check fails with the repair taken out (gh-52897961181).
  - Points 7 to 9 are reported to the coordinator. Not merged.
- 2026-12-31T04:24Z Read by the coordinator, 0fef98f9ac to 1fe94dab67: right, accepted. A handle that stays while its window is unmapped is left as it is, since an app's own exported handle does the same. It joins the 84th build next
- 2026-12-31T04:26Z Joined in kit/joint-84 (the 84th build)
- 2026-12-31T05:32Z assigned: kit-coordinator
- 2026-12-31T10:51Z checked: Landed on main; Apps and OS told
- 2026-12-31T10:51Z done

## Result

On main with the 84th desktop build. A file dialog that names no window comes in front when its app is in front. Apps and OS are told.
