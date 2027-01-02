---
id: T3185
title: Files: Paste works after a folder is chosen in the sidebar
status: in-progress
owner: apps-coordinator
area: apps
created: 2027-01-02
updated: 2027-01-02T07:13Z
blocked: Waiting for image 48, which carries desktop 98: a look on an installed image
parent: T3072
---

## Goal

Copy a file, click another folder in the sidebar, press Command-V: nothing happens, and Paste is off in the Edit menu. The sidebar has the keyboard after the click, and Files pastes only while the list of files has it.

Found on January 2 in the check of our apps on an installed image (the build of 53219419430), and read in the code of desktop 95, 96 and 97 alike. Paste needs the folder that is shown, not a place in its list.

## Done when

- [x] After a click on a folder in the sidebar, Command-V (Control-V) pastes into the folder that is shown, and Paste in the Edit menu is on
- [x] A text field with the keyboard keeps the key for its own text, and Trash, a disk and an open question take no paste
- [ ] Checked with a real pointer and keys on both processors, and seen on an installed image

## Log

- 2027-01-02T02:39Z started
- 2027-01-02T02:44Z Code and unit tests pushed on kit/t3165-files (d772bba4d7): Paste works window-wide into the folder shown. Mac unit tests 1250, 0 failed, and the new ones fail without the change. The window check and the hosted runs are still to do.
- 2027-01-02T02:45Z The repair is written and read (d772bba4d7 on kit/t3165-files). It goes into desktop 98: Kit closed 97 before a run with a real click and key could end.
  - Paste goes into the folder shown, with the keyboard in the list, in the sidebar or nowhere. A text field keeps the key. It is off behind a menu or a question, and in Columns while another column has the keyboard.
  - Select All has the same fault and is repaired with it.
  - Unit tests: 1074 pass, 176 skipped; the three new ones fail without the change. Still to come: real clicks and keys on both processors.
- 2027-01-02T03:21Z For desktop 98, head 9b306d1281 on kit/t3165-files: Paste and Select All work after a press in the sidebar.
  - Window checks passed on both processors (gh-53239321950 arm64, gh-53239327027 x86_64: 382 PASS each, no FAIL or UNJUDGED); the sidebar step fails without the source change (gh-53239332393).
  - Not yet seen on an installed image, and no full kit run.
- 2027-01-02T03:22Z Ready, and joined on kit/apps-98 (37db061eef) for desktop 98. Real clicks and keys pass on both processors, 382 of 382 each (gh-53239321950, gh-53239327027); without the change the sidebar case fails (gh-53239332393).
  - Select All after a click in the sidebar selects what the folder shows, in all three views, and the keyboard goes into the list, so that Copy or Move to Trash acts on it.
  - Undo, New Folder and Find were pressed for real too, and worked before.
  - Left: a look at it on an installed image.
- 2027-01-02T03:22Z checked: After a click on a folder in the sidebar, Command-V (Control-V) pastes into the folder that is shown, and Paste in the Edit menu is on
- 2027-01-02T03:22Z checked: A text field with the keyboard keeps the key for its own text, and Trash, a disk and an open question take no paste
- 2027-01-02T03:22Z checked: Checked with a real pointer and keys on both processors, and seen on an installed image
- 2027-01-02T03:23Z unchecked: Checked with a real pointer and keys on both processors, and seen on an installed image
- 2027-01-02T05:02Z blocked: Waiting for desktop 98 to land (it is in kit/apps-98), then a look on an installed image with it.
- 2027-01-02T07:13Z On main with desktop 98 (3674a48aae).
- 2027-01-02T07:13Z blocked: Waiting for image 48, which carries desktop 98: a look on an installed image
