---
id: T3185
title: Files: Paste works after a folder is chosen in the sidebar
status: in-progress
owner: apps-coordinator
area: apps
created: 2027-01-02
updated: 2027-01-02T02:45Z
parent: T3072
---

## Goal

Copy a file, click another folder in the sidebar, press Command-V: nothing happens, and Paste is off in the Edit menu. The sidebar has the keyboard after the click, and Files pastes only while the list of files has it.

Found on January 2 in the check of our apps on an installed image (the build of 53219419430), and read in the code of desktop 95, 96 and 97 alike. Paste needs the folder that is shown, not a place in its list.

## Done when

- [ ] After a click on a folder in the sidebar, Command-V (Control-V) pastes into the folder that is shown, and Paste in the Edit menu is on
- [ ] A text field with the keyboard keeps the key for its own text, and Trash, a disk and an open question take no paste
- [ ] Checked with a real pointer and keys on both processors, and seen on an installed image

## Log

- 2027-01-02T02:39Z started
- 2027-01-02T02:44Z Code and unit tests pushed on kit/t3165-files (d772bba4d7): Paste works window-wide into the folder shown. Mac unit tests 1250, 0 failed, and the new ones fail without the change. The window check and the hosted runs are still to do.
- 2027-01-02T02:45Z The repair is written and read (d772bba4d7 on kit/t3165-files). It goes into desktop 98: Kit closed 97 before a run with a real click and key could end.
  - Paste goes into the folder shown, with the keyboard in the list, in the sidebar or nowhere. A text field keeps the key. It is off behind a menu or a question, and in Columns while another column has the keyboard.
  - Select All has the same fault and is repaired with it.
  - Unit tests: 1074 pass, 176 skipped; the three new ones fail without the change. Still to come: real clicks and keys on both processors.
