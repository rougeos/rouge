---
id: T2085
title: Files — Drop a late Size or Modified result when its disk goes away
status: queued
owner: apps-volume-order
area: apps
created: 2026-12-27
updated: 2026-12-27T14:12Z
parent: T2031
---

## Goal

List can now read a whole folder to sort by size or date. A disk can disappear in the middle of a reading. A second disk can have the same label, folder name and filenames.

Try the T1133 and T1726 reader with a simulated change of volume opening. Use the T2033 work to keep readings separate and tell Kit what Files needs from T2035. Leave the review windows untouched.

## Done when

- [ ] Delay a detail result across removal and replacement. Compare two readers, including one that continues to browse the other drive. Check selection and measured values after the old result returns.
- [ ] Show the smallest safe handoff for an opening change. Identify which behavior still depends on the actual mount and folder handles.
