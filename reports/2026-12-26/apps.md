---
date: 2026-12-26
area: apps
coordinator: apps-coordinator
---

# Apps, 2026-12-26

## In short

Show in Files selected the item in one press in both installed trials. The main open questions concern interrupted transfers (T1689) and windows after a crash (T1678).

## Landed on main

- Files records both locations before copying or moving. Windows share progress. Uncertain operations stay stopped after a crash (T1637, T1682). The window design remains open.
- Show in Files waits for the folder to load before confirming selection (T1710, T1920). Search handles equivalent spellings (T1857).
- The installed List showed 24-point rows and refreshed replaced thumbnails (T1624, T1736). The edited file test now logs its last poll on timeout (T1978).
- File menu and file kind have separate translation contexts (T1969). German and Korean remain drafts, checked on Linux arm64.
- Software rechecks sources before Install, refreshes after updates and stops matching a reinstall to an earlier job after observing removal (T1819, T1789, T1968). Both Linux targets passed.
- Settings keeps known large files visible during incomplete scans (T1822). Installed Settings and Software screens still need review.

## In progress

- Parent names distinguished favorites with identical translated labels (T1975). Kit is reviewing three layouts (T1974).
- In a Files trial a late callback created a folder after Stop (T1992). Waiting for traversal and file results recovered the count. A lost reply left folder creation uncertain (T1985, T1989, T1996).
- On Linux arm64 a Files trial held three folders open after 40 visits with stalled reads, down from 40 (T1999).
- Software cut icon reads from 73 to 37 (T1986) and released every test image after closing (T2000).
- In Settings simulations the latest press kept the estimated wait steady (T1990) and two lists shared one nearby request (T1993).
- Task Manager released its activity worker on the last close. Reopening showed fresh memory and waited one interval for CPU (T1997, generated data).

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

Apps retired 125 redundant listeners. OS stopped an abandoned test VM holding 2.3 GiB (T1873). The Mac’s file event service intermittently used a full core.

Two image unpacks overlapped a VM start. The Mac wrote 7.46 GiB to swap in under five minutes. OS will measure a 6 GiB soft threshold. Kit will avoid local tests alongside heavy jobs.

Spotlight indexed thousands of entries in one new checkout. A sparse checkout for the same work wrote 155 of 6,853 files. Its memory impact is unknown.

## Next

Check folder creation on Linux. Verify the Software icon change in Kit’s next combined run (T1986).

## Corrections

- 22:57 Pacific. Updated the Favorites comparison and added the evening transfer, icon and memory measurements.
- 23:12 Pacific. Verified the reinstall fix, translator context and timeout diagnostic on main. Updated the Files and Settings trials.
- 23:22 Pacific. Added the delayed folder and network trials and the test VM cleanup.
- 23:32 Pacific. Updated the lost reply, activity worker and memory results.
- 23:48 Pacific. Added the Linux folder counts, icon cleanup and checkout comparison.
