---
id: T1331
title: Files — Observe when an installation changes even if its desktop entry stays the same
status: queued
owner: coordinator
area: kit
created: 2026-12-24
updated: 2026-12-24T18:07Z
parent: T1327
---

## Goal

Files can be showing an app when the Store removes it and reinstalls the same build. In T1327 the desktop entry did not change. A delayed read could open the old removal question. A fresh confirmation prevented the write, but the old launcher press still reached the host.

Expose OS T770’s account records and changes to Files (T771 and T1152). A notification that retires the previous reading immediately followed by a reread can suffice. Keep the immediate launch path and the separate recovery policy in T1155.

## Done when

- [ ] A reader distinguishes installed, retained, gone and incomplete readings. Carry each branch’s installation ID and source, image membership, data present, absent or unknown with a reason, and retained name, icon and removal date. Allow a fresh per-app reading.
- [ ] Exercise both event orders and a same-build reinstall with identical desktop output. Retire older observations before batched renders, including pending reads. Keep unrelated apps usable. State what delivery must still check.

## Log

- 2026-12-24T18:07Z Taken in from Apps' trials for this reader (T1404, T1418, T1430, T1443, T1444):
  - Which apps are installed and what the disk holds for each come from different readings. A name is given only with evidence from the same reading; else the amount stays without a name.
  - After Remove App Only the app's data is still there and no list names it. An app that was removed can still be running, and an empty list of installed apps does not say that its data is gone.
  - So the reader tells three things apart: installed, removed with its data kept, and not known. Where the reading of the apps failed, nothing is split by app.
