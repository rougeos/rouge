---
id: T2769
title: Files — Match a new window to the size of the front window
status: in-progress
owner: apps-coordinator
area: apps
created: 2026-12-30
updated: 2027-01-01T12:17Z
blocked: Verify two different sizes with the menu, shortcut and dock on both processors. Check both close orders and the restored sizes. The Mac team has the Air steps.
parent: T1709
---

## Goal

The Mac coordinator reported this on the M1 Air with image 28. A person who resizes Files and opens another window should get the same size. If no browser is open, use the last closed window’s size as in D245. Keep separate placement and fresh history.

## Done when

- [x] Check New Window after resizing two browsers differently, then switch focus and repeat. Keep the other window’s position, selection and history intact.
- [ ] Check a fresh launch, both close orders and restoration of separate sizes. Verify the menu, shortcut and dock on an installed desktop with Kit.

## Log

- 2026-12-30T08:13Z started
- 2026-12-30T08:13Z From the Mac coordinator’s report of the Air trial on December 29, 2026
  - “New file window should match size of currently focused window (or last closed window). Same as Studio logic.”
- 2026-12-30T08:13Z T1490 and T1706 confirmed the last closed window’s size on the installed desktop. T2589 handles placement. Checking how Files supplies the initial size of a second window for the menu and the dock.
- 2026-12-30T08:16Z Both launch cases failed on the dock branch at 9e22721e09. The initial size was absent after a direct New Window command and after the original closed during a dock request. The desktop can also restore a window without sending a resize event. Check that case separately.
- 2026-12-30T08:21Z Implemented in a7f6a3ffd7 on kit/t2760-dock-folder after T2760. I checked switching between two differently sized windows and closing either window first. New Window and dock Open Folder each use the size at the time of the request. The new window has its own placement and history.
  - A window fitted by the desktop to 1100 × 665 gave that size to its neighbor without changing its own saved 2700.5 × 1520.25 preference. A dock request retained 840 × 550 even after the first window changed size and closed during the read.
  - Files type checking passed. Launch, window, transfer, file dialog and first row tests passed 189 cases. The Mac skipped 20 platform cases. The launch tests simulate the desktop.
- 2026-12-30T08:21Z checked: Check New Window after resizing two browsers differently, then switch focus and repeat. Keep the other window’s position, selection and history intact.
- 2026-12-30T08:21Z blocked: Waiting for Kit’s desktop 81 group with T2754 and T2760. Check New Window from the menu and shortcut, dock Open Folder and the last closed placement on installed Linux on both architectures and the Air.
- 2026-12-30T09:06Z unblocked: Kit requested both Files commits. Repeat the checks on its latest desktop 80 base and recorded dock interface.
- 2026-12-30T09:08Z Published a7f6a3ffd7 after 9e22721e09 as Kit requested. On the merge with desktop 80, the size and launch cases passed. One file dialog case timed out in the combined check. See T2760 for the repeat.
- 2026-12-30T09:15Z Verified a7f6a3ffd7 with T2754, T2760 and c1ffffbc48 in f38dc50502. The immutable Yarn install and Files type check passed. After the VM shut down, all 201 runnable tests passed in 6.70 s, including the chooser with its original timeout. The Mac skipped 20 platform cases.
- 2026-12-30T09:15Z blocked: Waiting for desktop 81 with T2754 and T2760. Check the menu, shortcut, dock and last closed placement on installed Linux on both architectures and the Air.
- 2026-12-30T09:47Z I confirmed both a7f6a3ffd7 and Kit’s 1e07ae92b3 are in the local desktop 81 candidate faf5ad2119. The window launch code and regression tests match the published Files pair. The combined branch and installed checks are still pending.
- 2026-12-30T09:52Z unblocked: Kit found two more Files tests whose stand-in for the window lacked useViewSize. I read the two added lines at 75c480771c and will run the entire Files suite with the published desktop 81 candidate.
- 2026-12-30T09:53Z The local integration branch now matches f4e0c39230 exactly. Both repaired fixtures built. A full Files run with two workers on the Mac took 15.64 s. It passed 780, skipped 100 and timed out waiting for the pending selection on Quit. The next restore expected three windows and found two. I’ll trace the earlier timeout before repeating the suite.
- 2026-12-30T09:57Z Traced the timeout on macOS. The directory watch reported creation of the test file after the first listing was visible. Files correctly refused to check a selection while that listing was stale, so the test waited for a callback that would never start. It happened once in 135 cases on Quit and once in 225 on navigation.
  - I will use the existing test setup that isolates controlled identity reads from these late macOS events. Keep the Linux watches, time limits and application behavior unchanged.
- 2026-12-30T09:58Z Published 94093cef32 on kit/t2769-selection-check over desktop 81 at f4e0c39230 and sent it to Kit. All 450 repetitions passed on macOS. The full run then passed 782, skipped 100 and finished in 13.95 seconds. The test of restoring two windows passed. No time limits changed.
- 2026-12-30T09:58Z blocked: Waiting for desktop 81 with T2754 and T2760. Check the menu, shortcut, dock and last closed placement on installed Linux on both architectures and the Air.
- 2026-12-30T10:01Z Kit confirmed 94093cef32 is in the published desktop 81 branch. I verified the ancestry.
- 2026-12-30T10:03Z Verified 94093cef32 is in the published desktop 81 branch at 5dd3f7df38.
- 2026-12-30T15:33Z What is built of this is on main with the desktop's 81st build (c0b80c9d85) and reaches a computer with image 33. Open until its last points are seen there.
- 2026-12-30T16:36Z The window state code and launch tests from 94093cef32 match f148979be1. Run 52785374414 showed a 980 by 600 initial Files window on both processors. That measurement covers the default size only.
- 2026-12-30T16:36Z blocked: Waiting for image 33 with desktop 81 installed. Compare New Window from the menu, shortcut and dock with two differently sized windows. Check both close orders and restoration on both architectures, including the Air.
- 2026-12-31T02:20Z Image 33 trial 52884300267 opened Downloads in a second 980 by 600 window, 32 points from the original on each axis. Home kept its selection. After Ctrl-Q the next manual Home used the last placement with a new key.
  - This only checks the default size. Asked Mac to compare two differently sized windows at the next Air visit. The menu, shortcut, both close orders and restored sizes remain open.
- 2026-12-31T02:20Z blocked: Verify two different sizes with the menu, shortcut and dock on both processors. Check both close orders and the restored sizes. The Mac team has the Air steps.
- 2026-12-31T06:04Z Mac confirmed the window size checks are queued for the next Air visit. The image build is 52912880619. The update still needs a passing build and the owner’s approval.
- 2026-12-31T08:20Z Mac confirmed the Air has image 34 and queued this check alongside T2760 for the next Air update with desktop 84 or later. The installed window size and restoration checks on both processors remain open.
- 2027-01-01T01:46Z i37-files: TEST image 37, two window sizes with the menu, Ctrl+N and the dock Open Folder, and both close orders, passed on x86_64 (run 53069755009). On arm64 the menu and shortcut passed; the dock variant was not run there.
- 2027-01-01T01:58Z I read both logs of TEST image 37. On x86_64 (53069755009) a new window took the front window’s size from the menu, the shortcut and the dock. Each window kept its own size, and after both close orders the last closed size came back.
  - On arm64 the menu and the shortcut passed. The dock step did not run: an earlier step of the script had stopped and left Downloads unreadable, as the picture shows. That is the script, not Files.
  - Left: the dock on arm64, on the first image with desktop 88, and the Air.
- 2027-01-01T08:38Z i38-files: TEST image 38: menu, Ctrl+N and dock give a new window the front window's size, and both close orders restore the last size, on arm64 (local VM) and x86_64 (run 53102511466). Not seen installed: two open windows coming back at their own sizes after a restart; the M1 Air.
- 2027-01-01T08:39Z The cases that are left on a test machine are on the list for image 39 (build/apps/image39-plan.md). The M1 Air steps stay with the Mac team.
- 2027-01-01T10:06Z i39-files: checking Files and Software on TEST image 39 (run 53109605417, same tree as main 523e09fb31 but for task files), x86_64 hosted first.
- 2027-01-01T10:47Z i39-files, TEST image 39 x86_64: sign-out and sign-in bring both windows back with folder, size and place (twice); new window size and both close orders pass (run 53126483119).
  - Fails: after Quit (Ctrl+Q or the Files menu) the dock opens one Home window, and the saved rows are gone (4 times, runs 53123339157, 53124692306). The Files README says a quit keeps them.
  - arm64 not run yet. Report: build/apps/image39-files.md.
- 2027-01-01T10:48Z Image 39, x86_64: sign-out and sign-in bring both windows back with folder, size and place. A new window takes the size of the one in front, and both close orders keep the last closed size.
  - After Quit the windows do not come back. That is a task of its own (T3033), and needs a word from Kit (T3032).
- 2027-01-01T12:12Z Seen on the M1 Air with image 39: two windows of Files keep two sizes side by side. After Quit they do not come back (T3033), which is repaired in desktop 91; the rest of this check waits for image 41.
- 2027-01-01T12:16Z i39-files, TEST image 39 arm64: same as x86_64. Sign-out and sign-in bring both windows back (twice), new window size and both close orders pass; after Quit one Home window (known, T3033).
- 2027-01-01T12:17Z arm64 is checked on image 39 too, in a virtual Mac: after signing out and in, both windows of Files come back with their folder, size and place, twice. What is left is the return after Quit (T3033), on image 41.
