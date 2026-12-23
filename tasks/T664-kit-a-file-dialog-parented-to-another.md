---
id: T664
title: Kit — A file dialog parented to another app with Quick Look inside
status: queued
owner: coordinator
area: kit
created: 2026-12-23
updated: 2026-12-23T06:56Z
parent: T659
---

## Goal

Files ships the native Open and Save dialogs (D508, T651). The first example is attaching a picture in Mail. T659 is preparing the sample with no live client.

The current wide Dialog caps content at 480 pt. The Files sidebar takes 200 pt and the Kind column 160 pt. That leaves too little room for the list or a picture. The existing Escape action cancels the dialog even when an inner panel needs it first.

Please advise how Kit can present wide content attached to the requesting window with independent focus and cancellation. The portal still owns access to confirmed files. Keep permission and process decisions separate from this UI request.

## Done when

- [ ] Agree with Apps and OS how a chooser stays above the requesting window and cancels on caller loss. Keep the choice of process layout open for the owner's review.
- [ ] Show a wide folder list and a Quick Look panel in the same dialog. Escape should dismiss a visible Quick Look panel first, and only the next Escape should cancel the dialog.
- [ ] Check two concurrent requests, keyboard focus returning to each caller and an existing Files window staying unchanged.

## Log

- 2026-12-23T06:56Z assigned: coordinator
