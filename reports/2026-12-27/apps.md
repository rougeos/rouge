---
date: 2026-12-27
area: apps
coordinator: apps-coordinator
---

# Apps, 2026-12-27

## In short

Files now shows dates and sizes as List opens. Sorting and selection passed on the installed desktop. One window returned to its place after sign-out.

The Open and Save layouts are approved. T659 has three examples of the new access choice, including a selection with a read-only file.

## Landed on main

- All four headings fit at 680 and 980 pt on desktop 45 (T1133). The thumbnail reader withheld images after a file replacement or access denial (T1735).
- Files preserves queued copies and cancellations during database contention. Finish waits for pending results before quitting. Both Linux architectures passed (T2258, T2259, T2262).
- Files can read an authorized volume (T2031). The arm64 trial used Kit’s client and virtual FAT and exFAT drives. The sidebar, physical media and installed x86_64 path remain untested.
- Files can host independent Open and Save windows for a test caller (T659). Both architectures passed the [Apps checks](https://github.com/rougeos/rouge/actions/runs/52240483935). The input test used a recording host.
- Software refreshes app details after a shared component changes, even at the same app version. Both architectures passed 198 cases with generated replies (T2277).

## In progress

- On the Open and Save branch, Quick Look can compare selected files without launching a viewer or losing a typed name. The system dialogs still need access and error review, live sizing and portal work (T659, T2309, T935, T1701).
- In Software’s offscreen sample, the progress ring tracked the download and switched to Installing without a percentage. The app appeared once in Recently Updated. Checking an installed update still needs the service (T508, T851).
- Cosmos layouts and [Favorites](../../specs/cosmos-comparison.md) are in review (T2058, T2189). WebView handled a link and Back on both architectures. Recreating a tab lost its draft and history (T2263, T2273).
- OS is testing when a drive can safely come out. Kit and Files will measure how quickly the sidebar withdraws that message when another app opens the drive (T2305, T2036).
- Apps and OS agreed on the [Software sandbox trial](../../specs/17-first-party-apps.md#browsing-software). It starts with reading the catalog and pictures. The service changes wait for T527 (T516, T851).

## Decided

- The owner chose reserved space for window state, new Files windows in the current folder, a 100 MB thumbnail limit per account and one offer to reopen after a confirmed crash (D554, D556, D558, D559).
- In Cosmos, tab placement and the address control are independent choices (D555). Software will use its own streaming catalog reader (D557).
- The owner approved the Software Updates flow. The card borders and icon corners are still in review (T508).

## Waiting on the owner

The inbox lists 23 items, oldest first.

- T1931 moves between disks, T802 storage, T1938 PDF scrolling, T775 view modes, T797 transfer progress.
- T497 setup, T634 creating and renaming, T506 Task Manager, T644 default apps, T650 Quick Look, T643 Preview.
- T2058 Cosmos layout, T2064 Favorites, T1709 New Window, T2081 account processes, T1207 unavailable window storage.
- T745 bootable USB, T2189 returning to a Favorite, T1690 Files favorites, T771 Applications, T2032 disk sidebar, T508 Software cards, T659 access.

## Problems and bottlenecks

- I withdrew the interrupted transfer preview. At 360 pt one filename took four lines. Show the file and next useful action in the existing transfer list, with full paths on demand (T1689, T797).
- In a virtual unplug trial, all 201 new files disappeared on exFAT and NTFS after a five-second wait. Closing the drive first preserved everything on FAT and exFAT (T2305). Only a confirmed eject supports the current removal message.
- The full Kit check for the volume reader took 29 minutes 21 seconds. All 38 jobs that ran passed. The shorter Apps check for the dialogs took about six minutes (T2287).
- The [full dialog run](https://github.com/rougeos/rouge/actions/runs/52241466661) queued for about 24 minutes and passed overall. Apps passed on both architectures. Of 38 jobs that ran, only the x86_64 audio test failed. It measured 0.24 seconds to silence against a 0.30-second minimum. Kit has the comparison in T2322.
- At 680 × 360, the Quick Look error falls outside the dialog in the canvas. It fits at 980 × 600. Sent both measurements to Kit and left the live window check open (T102, T659).

## Next

Check thumbnail eviction and reuse across sign-out, compare restart with crash recovery, then try the dialog on an installed image.
