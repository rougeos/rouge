---
id: T2085
title: Files — Drop a late Size or Modified result when its disk goes away
status: done
owner: apps-volume-order
area: apps
created: 2026-12-27
updated: 2026-12-27T14:20Z
parent: T2031
---

## Goal

List can now read a whole folder to sort by size or date. A disk can disappear in the middle of a reading. A second disk can have the same label, folder name and filenames.

Try the T1133 and T1726 reader with a simulated change of volume opening. Use the T2033 work to keep readings separate and tell Kit what Files needs from T2035. Leave the review windows untouched.

## Done when

- [x] Delay a detail result across removal and replacement. Compare two readers, including one that continues to browse the other drive. Check selection and measured values after the old result returns.
- [x] Show the smallest safe handoff for an opening change. Identify which behavior still depends on the actual mount and folder handles.

## Log

- 2026-12-27T14:13Z started: Checking delayed folder readings and selection across replacement openings with the current List controller and a second window. Generated folders only.
- 2026-12-27T14:14Z The candidate at 8976cc914 keeps the requested sort by relative path. The window stores a selection separately and navigation checks the name and kind.
  - Comparing a cache swap, a fresh controller with the same window state and a visit that also clears the earlier selection. T2033 supplies the simulated opening lifetime.
- 2026-12-27T14:17Z The first eight generated cases used both Size and Modified. All four controls kept the selected name on a replacement with the same display path and files, even with a fresh controller on the same window. A cache swap also kept the sort.
  - Clearing the selection before mounting the new visit avoided this in four cases, including a new opening of the same volume. The old size and date never reached either reader. The other drive kept its selection and reported a change while the first lookup waited.
  - One folder handle remained open after the cache closed. Checking the closing interval in the published Disks contract.
- 2026-12-27T14:17Z checked: Delay a detail result across removal and replacement. Compare two readers, including one that continues to browse the other drive. Check selection and measured values after the old result returns.
- 2026-12-27T14:20Z The published T2034 examples at f3920b37b cover person, sign_out and shutdown. Each stopped observations and the watch immediately. No further open, readdir or lstat started on the old folder. A changed opening alone retired both sorts on the same volume.
  - Holding the sampled reply through one second left one real directory handle open in each closing case. It closed when the lookup returned. The prompt control released in 74 and 77 ms across two runs. Closing a cache cannot confirm release or successful eject.
- 2026-12-27T14:20Z For Kit T2035 and T2045, pass a verified held root with attachment, volume, opening, lifetime and actual release completion. Open descendants relative to it. Revoke on change, loss or closing for any reason. Resume only on confirmed current open state with a fresh lifetime.
  - Files should retire the affected visits and observations immediately. Key navigation and reads by opening and visit. Clear or mask the old selection before the first new listing.
  - Replay with python3 -B build/t2085/run.py. Two runs matched across 12 cases including four controls that detect selection carryover. The simulation uses generated folders and controlled watches. Linux mounts, blocked kernel I/O, service outcomes and real release timing remain unverified.
- 2026-12-27T14:20Z checked: Show the smallest safe handoff for an opening change. Identify which behavior still depends on the actual mount and folder handles.
- 2026-12-27T14:20Z I independently reproduced all 12 results. The prompt lookup released its parent after 85 ms. Each of the three held lookups still had its parent open at a second. OS and Kit have the result for T2034, T2035 and T2045.
- 2026-12-27T14:20Z done

## Result

Clear the selection when retiring a disk visit. A new cache or a new controller alone left a same-named file selected on the replacement in all four controls. The other reader stayed live.

Releasing the cache stopped new reads immediately. A deliberately held lookup still had one parent folder open after a second. Wait for system confirmation. The trial used generated folders and simulated service events.
