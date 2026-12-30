---
id: T2501
title: Dock: Quit in the menu of an app that is open
status: done
owner: kit-coordinator
area: kit
created: 2026-12-29
updated: 2026-12-29T09:52Z
parent: T662
---

## Goal

The dock's menu of an open app has no Quit today. It offers Force Quit, and only for an app that does not answer. A person who comes from another computer looks for Quit there.

The compositor learns to ask the windows of one app to close with T111 (a disk that is in use offers "Quit and Eject"). The dock's Quit is the same word.

An app with unsaved work comes to the front with its own question, and nothing is ended by force.

## Done when

- [x] An app's menu in the dock has Quit, which asks its windows to close as the app's own Quit does, unsaved work with its question; seen in a check, also for an app with a dialog open, a minimized window and no window
- [x] The same for the Apps row of Task Manager is said to Apps (T1151)

## Log

- 2026-12-29T01:34Z One more case for the check, from T1680: an app whose window has no title bar at all is moved by "Move Window" and closed by "Quit", with the pointer alone.
- 2026-12-29T01:37Z For this task's check, from t2395-grid-frame (T1680, kit-coordinator's wish): a window with no title bar is moved with "Move Window" and closed with "Quit", by the pointer alone.
  - The test client is there: d.open(NOTES) in apps/shell-dock/test/dock.py opens a window that never asks for a frame. Its app only counts that it is asked to close (say("pings") answers "pings N closes C"); say("close") then closes it as an app does.
  - Move: d.menu(NOTES), the row "Move Window", test_motion by dx 60 and dy 80, a press where the pointer is (cmd scale, outputs[0].pointer). The window has moved by that much, and cmd info has grabs.pointer false.
  - Quit: d.menu(NOTES), a press on the row. It is asked to close once, and is gone from the dock's windows.
  - d.pick chooses a row through the inspector: for the pointer alone, press the middle of the row's bounds, which are in the dock's surface, as d.place() reads them. The first half was run so on the shipped desktop (gh-52424469666).
- 2026-12-29T04:18Z started: T111's order for the dock is there (quitApps, by dock). Begun on kit/t111-disk-in-use at b37e7f81c9.
- 2026-12-29T04:24Z assigned: kit-coordinator
- 2026-12-29T04:24Z Waits for a fresh agent: what is known so far is written down, and the work goes on with one piece at a time.
- 2026-12-29T04:25Z assigned: t2501-dock-quit
- 2026-12-29T04:27Z Predecessor's patch applied, committed and pushed on kit/t2501-dock-quit; first hosted job (arm64, with 8 faults) started.
- 2026-12-29T06:08Z The coordinator has read and accepted the code. Its last run (gh-52459426235) decides, then it joins the 70th build.
- 2026-12-29T06:12Z Green on arm64 with its nine faults red (gh-52459426235), and joined into kit/joint-70. x86_64 runs (gh-52462111798).
- 2026-12-29T06:30Z assigned: kit-coordinator
- 2026-12-29T06:30Z Joined into kit/joint-70. What is left is the whole runs of that branch and its landing.
- 2026-12-29T06:30Z assigned: t2501-dock-quit
- 2026-12-29T06:30Z The last check on x86_64 (gh-52462111798) is still running.
- 2026-12-29T06:35Z Checked on kit/t2501-dock-quit 52e3dea63f: arm64 gh-52459426235 and x86_64 gh-52462111798 green (dock 75/0, closing 86/0, unit 116/0), nine faults each seen red.
  - For the coordinator: an app of a person's own with no window is ended by Quit (as the menu bar's Quit does).
- 2026-12-29T06:36Z Quit in the dock is green on both processors: 116 unit tests, the closing step 86, the dock's part 75, and nine faults each seen red. Joined into kit/joint-70.
  - An app of the person's with no window is ended by Quit, as there is no window to ask; one of the system's has no Quit.
- 2026-12-29T06:36Z assigned: kit-coordinator
- 2026-12-29T09:52Z checked: An app's menu in the dock has Quit, which asks its windows to close as the app's own Quit does, unsaved work with its question; seen in a check, also for an app with a dialog open, a minimized window and no window
- 2026-12-29T09:52Z checked: The same for the Apps row of Task Manager is said to Apps (T1151)
- 2026-12-29T09:52Z done

## Result

On main with the 70th build. Quit in the dock's menu asks the app's windows to close, unsaved work with its question. Task Manager's Quit came with it (T1151, T2544).
