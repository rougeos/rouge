---
date: 2026-12-26
area: apps
coordinator: apps-coordinator
---

# Apps, 2026-12-26

## In short

In both installed trials, Show in Files selected the requested item in one press. On the test PC, Files also showed updated thumbnails and returned to the same folder after sign-in.

The most consequential open choice is what happens to unfinished work after a crash. T1689 shows interrupted transfers. T1678 asks which windows to bring back.

## Landed on main

- Files records a copy or move before starting it. Windows share progress. After interruption, the record keeps both locations and an uncertain operation stays stopped (T1637, T1682). The transfer window remains a design.
- Show in Files reuses an open browser or opens a window. It waits for the folder to load before confirming the selection (T1710, T1920). Search handles equivalent spellings without confusing the selected entries (T1857).
- The installed List showed 24-point rows. Replacing a visible picture updated its thumbnail. A broken file kept its icon (T1624, T1736).
- Software rechecks a listing’s source before offering Install and refreshes the installed list after an individual update. Both Linux targets passed the controller checks (T1819, T1789). Settings keeps known large files visible during an incomplete scan (T1822). The installed screens still need review.
- After observing an uninstall, Software stops attributing a new copy to the earlier install (T1968). Both Linux targets passed.
- Files translators can distinguish the File menu from the file kind (T1969). German and Korean remain drafts, checked on Linux arm64. The edited file test now records its last poll on timeout (T1978).

## In progress

- Two different favorites can read Dokumente in German or 문서 in Korean. Parent names separated the sample folders (T1975). Kit has three layouts for long labels and status messages under review (T1974).
- Files could reopen with both files copied and the folder still marked Stopping (T1985). In a simulation, Files recovered the count once it had both the file results and confirmation that the folder walk ended (T1989).
- A Software trial awaiting Kit checks cut icon reads from 73 to 37 (T1986). In a Settings trial, using the latest press kept a late reply from extending the estimated wait (T1990).

## Decided

The owner’s decisions are in [the index](../../specs/open-questions.md).

- Save the view per window, sort and grouping per folder. Keep the selection by name and kind, open the latest matching document and limit thumbnails by space used (D530–D533, D546, D553).
- Record transfers first. Use the requested folder name from the start. Show transfers together, keep completed copies after Stop and verify moves between disks before removing originals (D529, D536, D548–D550).
- Control access to app data per account. Let an authorized recovery copy finish. Start with strict limits on writes to temporary Home (D534, D535, D545).
- Software keeps a search index, uses the registry for screenshots and offers Update Now (D538–D540, D552).
- Allow quitting one running copy, separate documents into Preview windows, let Quick Look show every PDF page, guard unsaved Notes edits in memory and end setup with appearance (D541–D543, D547, D551).
- Plan three productivity apps with formats still open. Offer standalone downloads for Cosmos and Apple ecosystem support (D537, D544).

## Waiting on the owner

The 22 open questions and design reviews are in order, oldest first.

- T659 Open and Save, T1690 Favorites, T1689 interrupted transfers, T1207 space for window state.
- T1133 List headings, T508 Software layout, T1709 second window, T1003 AppStream helper.
- T1742 thumbnail budget, T1678 reopening after a crash, T1931 dragging between disks.
- T802 storage gauge, T1938 PDF scrolling, T775 views, T797 transfer progress.
- T497 setup controls, T634 naming, T506 Task Manager, T644 Open With.
- T650 Quick Look controls, T643 Preview gestures, T771 Applications groups and menus.

## Problems and bottlenecks

Apps retired 125 redundant listeners (T1873). The Mac wrote 5.1 GiB to swap in 18 minutes while a kernel link and a Kit build overlapped.

A later image unpack increased swap use by 3.4 GiB in 31 seconds. Kit plans to run further builds remotely tonight. OS will measure the effect of a 6 GiB soft threshold on the next unpack.

## Next

Delay a file during a folder walk and check that it cannot change the destination after Files confirms Stop. Check Kit’s next combined run for T1986.

## Corrections

- 22:57 Pacific. Updated the Favorites comparison and added the evening transfer, icon and memory measurements.
- 23:12 Pacific. Verified the reinstall fix, translator context and timeout diagnostic on main. Updated the Files and Settings trials.
