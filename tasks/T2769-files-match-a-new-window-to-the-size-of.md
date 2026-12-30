---
id: T2769
title: Files — Match a new window to the size of the front window
status: in-progress
owner: apps-coordinator
area: apps
created: 2026-12-30
updated: 2026-12-30T09:15Z
blocked: Waiting for desktop 81 with T2754 and T2760. Check the menu, shortcut, dock and last closed placement on installed Linux on both architectures and the Air.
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
