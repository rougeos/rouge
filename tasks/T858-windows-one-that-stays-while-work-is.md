---
id: T858
title: Windows: one that stays while work is under way, and a question before the app quits
status: in-progress
owner: t486-app-lifetime
area: kit
created: 2026-12-23
updated: 2026-12-23T15:30Z
---

## Goal

An app with work under way stays visible until the work is done or stopped, and says so before it quits.

The owner on Files' transfers (T799, 2026-12-23): "We will not kill the Files app on last window close, it's a special app. So it keeps on running. But we need the transfers to be visible somehwhere. So I think if the user collapsed the transfer into the standard window, and the last window gets closed, it restored the dedicated, unclosable transfer window."

What the framework owes an app:

- A window that cannot be closed while the app says so. Its close control shows it, and closing from outside (the title bar, the dock, a key) does the same as the control.
- A request to quit that the app hears before anything is torn down. It can finish first, stop safely, or ask the person.
- The same question before the person signs out, restarts or shuts down. The session asks, and names the app and its work. The base ends every app with SIGTERM today and asks nothing; its side is a task of the OS area.

An app can never hold the person: force quitting always works, and signing out can always go on.

It needs no second window at once (T820): the transfer window opens as the last browser window closes, which an app can do today.

## Done when

- [ ] The interface is agreed with the apps coordinator (Files) and the OS coordinator (the session's end) before any code
- [ ] A window that cannot be closed looks and behaves so on Linux and on a Mac; it can again as soon as the app says so
- [ ] The app is asked before it quits, on every way out but a forced one, and an app that does not answer in time is named to the person
- [ ] The checks see each way to close and to quit, and each is seen to fail once

## Log

- 2026-12-23T14:50Z started
- 2026-12-23T14:50Z Begun, on the interface only: a short proposal for the apps coordinator (Files) and the OS coordinator, before any code.
- 2026-12-23T14:55Z The interface is proposed, nothing built: kit/docs/proposals/work-under-way.md on kit/t858-work-under-way, cc6f4581e.
  - An app says that its window cannot be closed, and that it has unfinished work; a quit then asks the app first, and the same word reaches the login service's list.
  - Sent to the apps coordinator and the OS coordinator, five points each. Code waits for their agreement.
- 2026-12-23T14:57Z The apps coordinator agrees to the interface, with one correction: closing the last browser window must leave no moment without a window on screen.
  - The rest as proposed: one value for the whole queue; 200 ms at the session's end is enough; the transfer window refuses both close and minimize; Files has no Quit in its menus; the text names no file, folder or disk.
  - The kit coordinator has cleared steps 1 and 2 without waiting for the OS side. Begun: step 1, a window that cannot be closed or minimized.
- 2026-12-23T15:09Z Step 1 is written and pushed (82a92531a), its first hosted run started with macOS.
  - The refusal is in the app's process, before the app is told anything. A Mac's two buttons are set by a call of our own, no renderer patch.
  - An app that is stuck cannot hold its window: a refused close asks it whether it is there, and past the busy limit the next close closes it.
- 2026-12-23T15:16Z Step 2 is written on a branch of its own (kit/t858-quit-question), not yet compiled; it goes to a run when step 1's has passed.
  - The handover, as the apps asked: no window is gone between the browser and the transfers, with one window an app and nothing new to call.
  - While work is set, the close of the last window is held: onClose is called and the window stays on screen, at most half a second.
  - If the app's commit renders another <Window>, its content is drawn in that same window. If it renders none, the window goes then.
- 2026-12-23T15:22Z On the hosted Mac, step 1 passed with real presses: close and minimize are off and do nothing, zoom works, and once the app says so close ends it. Its behaviour parts on Linux are still running.
  - Step 2 is pushed on kit/t858-quit-question, with main merged, and its first run is started with macOS.
- 2026-12-23T15:25Z The job that takes each rule of steps 1 and 2 out, to see its check fail, is written: eight in the backend, five in JavaScript. It waits for room on the build machine (14 GB free, a run needs 15).
  - Both hosted runs are still going: step 1's Linux behaviour parts, step 2's build.
- 2026-12-23T15:30Z Step 1's run has one failure so far: assistive.tree.controls, the stored accessibility tree of the test page.
  - The whole difference is the second window frame that this change adds to that page. A screen reader is given its Close and Minimize as not enabled, with no action, which is what is wanted.
  - The stored tree is brought up to date from what the run read, committed and not pushed: the run is still going. Step 2's run will show the same failure.
  - The next run compares the whole tree again.
