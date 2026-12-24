---
id: T1331
title: Files — Observe when an installation changes even if its desktop entry stays the same
status: queued
owner: coordinator
area: kit
created: 2026-12-24
updated: 2026-12-24T08:10Z
parent: T1327
---

## Goal

Files can be showing an app when the Store removes it and reinstalls the same build. In T1327 the desktop entry did not change. A delayed read could open the old removal question. A fresh confirmation prevented the write, but the old launcher press still reached the host.

Expose OS T770’s account records and changes to Files (T771 and T1152). A notification that retires the previous reading immediately followed by a reread can suffice. Keep the immediate launch path and the separate recovery policy in T1155.

## Done when

- [ ] A reader distinguishes installed, retained, gone and incomplete readings. Carry each branch’s installation ID and source, image membership, data present, absent or unknown with a reason, and retained name, icon and removal date. Allow a fresh per-app reading.
- [ ] Exercise both event orders and a same-build reinstall with identical desktop output. Retire older observations before batched renders, including pending reads. Keep unrelated apps usable. State what delivery must still check.
