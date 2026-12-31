---
id: T1151
title: Task Manager — Ask the desktop to quit the selected running copies
status: in-progress
owner: kit-coordinator
area: kit
created: 2026-12-24
updated: 2026-12-30T07:31Z
blocked: T662: the common way in which the desktop asks an app to quit. T1148 is settled: D541 has both scopes.
parent: T506
---

## Goal

Task Manager shows one total per app today (T788). A person wants to quit an app from that row (T506). Use the same desktop action as the dock and menu bar (T662). T1148 asks the owner which copies a row can target. Wait for that answer before settling the interface.

Example. Two copies are running. The person picks a target, then one copy exits and a third starts while the person is reading the warning. The new copy must be left alone. The row name or a process number cannot identify the intended launches.

## Done when

- [ ] Offer the running copies behind the current account’s total as needed for T1148. Bind a choice to the service manager’s original launch identifiers. Recheck the chosen launches at handoff. Report a departed target without substituting another.
- [ ] Only the trusted Task Manager may request these actions. The desktop performs them. Refuse another account, an ordinary app caller and any service outside the allowed app set.
- [ ] Reuse T662 for a normal Quit that respects unsaved work and a separate Force Quit for the selected launch units. Apply the same confirmation decision as the desktop. Exercise restarts, refusals and a copy still doing work.

## Log

- 2026-12-24T01:25Z blocked: T1148 asks how a Task Manager row should target multiple launches. T662 covers the common desktop behavior.
- 2026-12-24T01:25Z Placed in the plan behind T1148 (the owner's answer) and T662's steps 2 and 3: the same function ends an app for the dock, the bar and the Task Manager.
- 2026-12-24T01:25Z assigned: kit-coordinator
- 2026-12-24T09:45Z T1369 generated 64 and 36 MiB for two starts. One ended and a new 12 MiB start appeared before the next usage poll. Task Manager still had 100 MiB beside the new launch list until the following 76 MiB reading. A same-size replacement did not even cause a usage notification.
  - Capture the original start IDs with the choice. On a later press, recheck those exact launches, never substitute the new one or wait for a changed total. Scope in T1148 stays open.
- 2026-12-25T10:25Z From the OS side, tried three times on the test PC with Chromium: an app is ended by stopping its unit or scope through the person's service manager, not with `flatpak kill`. After `flatpak kill` a helper process and its scope stay (about 25 MB, no window, not listed by `flatpak ps`), which would look like an app that still runs. An app can have more than one scope.
- 2026-12-27T00:07Z blocked: T662: the common way in which the desktop asks an app to quit. T1148 is settled: D541 has both scopes.
- 2026-12-27T22:52Z Wish of the apps' coordinator (from T2233): an app is still running when another version with another name is installed under the same id. Its row then takes the new name.
  - To build with this task: each running copy says which installation it was started from and whether that is still the installed one, and keeps the name from the moment the desktop saw it start. A copy whose start nobody saw has the id alone.
- 2026-12-28T12:50Z Kit confirmed to Apps that the read-only launch list can come before T662. T506 can use the original launch IDs, names, start times and available readings independently. Quit and Force Quit still depend on T662.
- 2026-12-29T05:01Z assigned: t1151-quit
- 2026-12-29T05:01Z Moved up: the owner found Task Manager's buttons disabled on the test PC (T2544). Force Quit can be wired by the app now, with what the framework has. This task builds the other half, a Quit that lets the app ask about unsaved work.
- 2026-12-29T05:07Z started
- 2026-12-29T05:07Z Design: a private Wayland global rouge_quit_v1, offered to the image's Task Manager alone by the unit it connected from. A press on it per order, copies named by their launches' start ids.
  - Compositor part on kit/t1151-quit; a hosted job is building and checking it.
- 2026-12-29T05:16Z The framework's call is pushed at 2515e390c5: quit(copies) with one answer a copy (the apps team builds against it). A hosted job is checking the compositor, the framework and one app end to end, with three faults put back.
- 2026-12-29T06:01Z The coordinator has read the code: a copy is named by its own start, windows are only asked to close, one order for one press. Both outside readings run.
- 2026-12-29T06:09Z Both outside readings received, judged. One repair round: an answer for every copy in every case, and a second Quit no longer takes the first one's place.
- 2026-12-29T06:14Z Review repairs (nine points) pushed at 2d85fc9b65: an order stands beside another copy's, answers within 3 s, a launch is looked up as it is now.
  - Hosted jobs running on both processors, with a keyboard trial and an X11 trial.
- 2026-12-29T07:11Z Built and checked on kit/t1151-quit, head 4123bf77e7: quit(copies) in @rouge-kit/system, the compositor's part and its checks, passing on arm64 (gh-52468211451) and x86_64 (gh-52468228741).
  - Tried: Space on the button quits; Return does not press an ordinary button; an X11 app answers noWindow today, as its window belongs to its X server's unit.
  - Not tried on a real system: the service manager's ids on control groups. For the coordinator to review and land.
- 2026-12-29T07:15Z assigned: kit-coordinator
- 2026-12-29T07:15Z Joined into the 70th build, with the Task Manager's own buttons (T2544). The code was read; its quick checks are green on the joined tree. The whole runs follow.
- 2026-12-29T07:22Z The joined tree of the 70th build compiles with it, and the unit tests of the compositor (716) and the portal (105) pass. The interface's written list has to be written again after the merge; that job runs.
- 2026-12-29T09:52Z On main with the 70th build (321a7949e8), green in its checks. It stays open until it is seen on the test PC with image 26.
- 2026-12-30T07:12Z The owner, 2026-12-29, using the M1 laptop (image 28, the desktop's 72nd build): "In Task manager, force quit worked, quit did not work (on task app)." To find out: whether a later build repairs it (T2656, T2544), or whether it still happens on main.
- 2026-12-30T07:14Z started
- 2026-12-30T07:14Z Looking at why Quit did nothing on the Tasks app on image 28, and whether it still happens on main. Image 28 had the fault of T2648 (Quit reached no app at all). Now trying main with the real Tasks app and a real service manager.
- 2026-12-30T07:31Z Reproduced on a hosted machine (gh-52701451638): Fedora 44 with a real service manager, our compositor, the real Tasks app, the real quit.
  - On main Quit ends Tasks, started either way (by the test image's opener, or as a unit of the app's own name): the answer is asked and the unit is gone.
  - With the compositor of image 28 both ways answer noWindow and Tasks stays, though the service manager's start link is there: the old compositor read a mark that a person's manager does not write (T2648). Already repaired in desktop 76; no code change here.
  - Task Manager did say something then: Couldn't ask to quit. Not looked at on the laptop itself.
- 2026-12-30T07:31Z Task Manager does tell the person when Quit cannot be sent, and Force Quit stays ready beside the message. One gap, read from the code and not tried: Files runs on without a window, so Quit only closes its window and Task Manager keeps saying it asked; with no window it says it couldn't ask. The trial's script is on kit/t1151-quit-tasks (not for landing).
