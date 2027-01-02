---
id: T3185
title: Files: Paste works after a folder is chosen in the sidebar
status: queued
owner: apps-coordinator
area: apps
created: 2027-01-02
updated: 2027-01-02T02:24Z
parent: T3072
---

## Goal

Copy a file, click another folder in the sidebar, press Command-V: nothing happens, and Paste is off in the Edit menu. The sidebar has the keyboard after the click, and Files pastes only while the list of files has it.

Found on January 2 in the check of our apps on an installed image (the build of 53219419430), and read in the code of desktop 95, 96 and 97 alike. Paste needs the folder that is shown, not a place in its list.

## Done when

- [ ] After a click on a folder in the sidebar, Command-V (Control-V) pastes into the folder that is shown, and Paste in the Edit menu is on
- [ ] A text field with the keyboard keeps the key for its own text, and Trash, a disk and an open question take no paste
- [ ] Checked with a real pointer and keys on both processors, and seen on an installed image
