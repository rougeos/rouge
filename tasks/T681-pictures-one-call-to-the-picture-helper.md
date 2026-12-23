---
id: T681
title: Pictures: one call to the picture helper for every app
status: queued
owner: t102-quick-look
area: kit
created: 2026-12-23
updated: 2026-12-23T07:38Z
---

## Goal

One call for every app that shows a picture it did not make: Quick Look, Files' rows, Preview.

It starts the base's picture helper (T675) with an open file and gives back pixels the framework can draw, or a typed error. No app starts the helper by itself.

Asked by the apps side on 2026-12-23, after both sides read the helper's proposed interface.

## Done when

- [ ] The call takes an open file, a size in display pixels, fit or fill, and a page; it can be canceled; it gives a DecodedImage with the original size, the number of pages and the kind, or one of the helper's error words
- [ ] What the helper sends is checked before it is believed: one short line, whole sizes no larger than asked, exactly that many bytes
- [ ] A picture being looked at does not wait behind thumbnails; canceled helpers do not pile up while an arrow key is held (measured)
- [ ] An app in a sandbox of its own: how it reaches the helper is settled with the OS coordinator, or written as a limit
- [ ] On main, with its entry in changes.md; the apps coordinator told

## Log

- 2026-12-23T07:38Z Two requirements from Files' thumbnail queue (T524), taken for the call's interface
  - A canceled call settles only when its helper has gone: the queue holds one of its two slots until then. The picture being looked at does not wait behind thumbnails.
  - The call never closes the caller's open file: Files compares the file's metadata before and after the decode. Quick Look closes its own file itself.
