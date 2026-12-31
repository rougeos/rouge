---
id: T2760
title: Files — Open a folder from the dock in a new window
status: in-progress
owner: apps-coordinator
area: apps
created: 2026-12-30
updated: 2026-12-30T16:36Z
blocked: Waiting for image 33 with desktop 81 installed. Open a folder from the dock with zero windows and with one. Verify the first selection, unavailable folder, ordinary launch and dock indicator on both architectures, including the Air.
parent: T1709
---

## Goal

Follow Open Folder from the dock to Files. A person working in an existing window should keep their place when they open a folder from the dock.

## Done when

- [x] Identify the request and agree with Kit how to distinguish it from ordinary launches and other folder requests.
- [ ] Check the first window, a second one with the original selection intact, and an unavailable folder. Check launching Files normally still works.

## Log

- 2026-12-30T07:25Z started
- 2026-12-30T07:25Z Mac reported that Open Folder in the dock should open a new window on the Air. Kit’s open request supplies only paths. There is no way for Files to tell the dock from other requesters on that path.
- 2026-12-30T07:25Z blocked: Kit is checking how the dock can request a new folder window. Today an open request contains only paths. Keep other callers’ behavior until the scope is settled.
- 2026-12-30T07:26Z Lead coordinator, December 29, 2026
  - “confirmed — keep it scoped to Dock "Open folder" opening a new Files window (via a dedicated new-window action/flag from the dock), without changing unrelated external folder requests.”
- 2026-12-30T07:26Z blocked: Waiting for the dedicated request from Kit. The lead confirmed that only Open Folder from the dock should open a new window.
- 2026-12-30T07:27Z Kit's half is agreed: the dock's Open Folder sends the ordinary opening with one more optional field, isInNewWindow, and Files shows the folder in a new window when it is there. No other folder request changes, and the base needs no change. Being built with T2754.
- 2026-12-30T07:28Z checked: Identify the request and agree with Kit how to distinguish it from ordinary launches and other folder requests.
- 2026-12-30T07:28Z unblocked: Kit confirmed isInNewWindow on folder open requests. Handle the flag in Files and return the new window’s ID. Await Kit T2754 for the published launch type.
- 2026-12-30T07:30Z The launch handler always picks the focused browser before it checks the request. I’ll route a flagged Open to a separate browser and keep the same folder checks and reply path.
- 2026-12-30T07:31Z All three dock tests failed against the existing code. The second request returned the first window in both startup modes. Closing it also canceled a separate request for another folder.
- 2026-12-30T07:32Z The three cases now pass, along with 98 other launch tests and the Files type check. Ten Linux cases were skipped on the Mac. Checking two requests arriving while the first window is still loading.
- 2026-12-30T07:32Z I held the first read open and asked for another folder. When Files had a last closed window, both openings claimed its placement ID. Reserve that place only for the first window and check it again at the database write.
- 2026-12-30T07:35Z The first window now keeps its place if the second finishes opening first. Both launches return the right IDs. The dock request also finishes when the person closes the original window.
  - Files type checking and all four new cases passed. The launch and window tests passed 154 cases and skipped 19 on the Mac. The installed dock and Linux checks still need Kit T2754.
  - One earlier run timed out while checking a pending selection at Quit. This also occurred in two of three repeats on untouched 801ca31cba. All three repeats with these changes passed.
- 2026-12-30T07:38Z I checked the window reservation and the four regressions against Kit’s published launch interface at e03cf878d3. The Files change uses the new field directly. It is 9e22721e09 on kit/t2760-dock-folder, ready to join Kit’s build 81 group.
  - Files type checking and 184 tests passed with Kit’s branch, including the transfer request cases. The Mac skipped 20 platform cases. Linux and the installed dock still need checks.
- 2026-12-30T07:38Z blocked: Waiting for the Kit build 81 group with T2754. Verify the dock command on Linux and the Air, including a second window with the first window’s selection intact.
- 2026-12-30T08:21Z Kit has been asked to include a7f6a3ffd7 (T2769) after 9e22721e09 in desktop 81. The dock request keeps the front window’s size even if that window closes while Files reads the folder.
- 2026-12-30T09:05Z unblocked: Kit requested the published Files pair for build 81. Verify the same commits on the new Yarn base c1ffffbc48 with T2754.
- 2026-12-30T09:08Z Published kit/t2760-dock-folder at a7f6a3ffd7 for Kit and merged the same commits locally with c1ffffbc48 at f38dc50502. The offline immutable Yarn install and Files type check passed. The combined tests took 62 s beside the arm64 VM. The chooser test hit its 10 s limit at 10.74 s. The other 200 ran successfully and the Mac skipped 20. Repeat without the VM.
- 2026-12-30T09:15Z After the VM shut down, the full Files, dock and launch path repeat on f38dc50502 took 6.70 s. It passed 201 cases and skipped 20 platform cases on the Mac. The chooser case finished in 1.80 s with the same 10 s limit. Sent Kit the result for both published commits.
- 2026-12-30T09:15Z blocked: Waiting for desktop 81 with T2754. Verify the dock command on installed Linux and the Air, including a second window with the first window’s selection intact.
- 2026-12-30T09:23Z I checked Kit’s updated T2754 with the Files browser and chooser shortcut table and menus. At e03cf878d3 the registry ignored Command-Q. At e93133d028 it sent Quit once and Command-W still sent Close. Both Kit shortcut conventions passed in a local Mac check. Sent Kit the comparison.
  - This covers command dispatch only. On desktop 81, close the Files windows and check the dock indicator before opening a folder from the dock again.
- 2026-12-30T09:46Z Both halves are in Build 81: the dock asks for a new window (1e07ae92b3), and Files opens one (9e22721e09).
- 2026-12-30T15:33Z What is built of this is on main with the desktop's 81st build (c0b80c9d85) and reaches a computer with image 33. Open until its last points are seen there.
- 2026-12-30T16:36Z I compared startFiles.tsx, windowState.ts and the launch tests from 94093cef32 with the image 33 pin f148979be1. They match. On both processors, behavior shard 7 passed all 108 Files Home checks. The real dock and an unavailable folder still need an installed session.
- 2026-12-30T16:36Z blocked: Waiting for image 33 with desktop 81 installed. Open a folder from the dock with zero windows and with one. Verify the first selection, unavailable folder, ordinary launch and dock indicator on both architectures, including the Air.
