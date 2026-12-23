---
id: T102
title: Quick Look: see a file at once from anywhere files are shown (D168)
status: in-progress
owner: t102-quick-look
area: kit
created: 2026-12-17
updated: 2026-12-23T06:38Z
---

## Goal

For the desktop's vision, not for now.

The owner, 2026-12-17: "To add to the DE vision: quick look/preview equivalents." (D168).

This task is the Quick Look half: from a selected file anywhere the desktop shows files (the Files app, an open or save panel, the desktop, an attachment), one key shows the file at once in a light panel, without opening an app, and the same key or Escape dismisses it.

Open points are Q163:
- which key and where it works,
- which kinds of file are shown at launch and how an app adds a kind (the previewer runs on files the user has not opened, so it must be sandboxed),
- what the panel offers (paging, zoom, play, open with, share, markup),
- and how it is drawn so that it appears instantly.

Created by the OS coordinator from the owner's message; the kit coordinator owns it.

## Done when

- [ ] A design put to the owner: where it works, the kinds of file at launch, how previewers are added and confined
- [ ] Space on a file in Files shows it and dismisses it, for images, PDFs, text, audio and video

## Log

- 2026-12-17T23:27Z assigned: kit coordinator
- 2026-12-17T23:27Z Taken by the kit coordinator; queued for the vision, not started (the owner: for the DE vision, not for now).
  - It leans on the Files prototype and on a sandbox for previewers, neither of which is there yet.
- 2026-12-23T06:37Z assigned: t102-quick-look
- 2026-12-23T06:37Z Moved to the front of kit's plan. The owner, 2026-12-23, in T118: "Quick look is more important than preview by the way. Even though they will probably share some code."
  - Files is the first place to try it (T650, the apps side), in one round with the owner, in Files.
  - Who ships the panel is the owner's open choice in T651 (with Files, or in the desktop). Kit's part is the same in each case: the interface an app calls (show, update, dismiss), and what the framework lacks for such a panel.
  - First step: that interface as a one-page proposal, sent to the apps side before anything is built on it. PDF is left out of the first sample, on the OS side's advice (T640).
- 2026-12-23T06:37Z started
- 2026-12-23T06:38Z Stage 1 started: the interface proposal, on kit/t102-quick-look cut from main at 5b2fd15d2.
  - Read so far, from the code and not run: the Window element, the overlay prop, popups in a surface of their own (T535), the Files app, the table's keys, the compositor's focus on a new window.
  - An app has one window today, and a new window takes the keyboard when it is mapped: the two facts that decide what can carry the panel.
