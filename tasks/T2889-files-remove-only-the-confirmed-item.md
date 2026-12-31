---
id: T2889
title: Files — Remove only the confirmed item when emptying Trash
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-31
updated: 2026-12-31T07:23Z
parent: T2885
---

## Goal

Files can move a Home item to Trash and put it back. Kit does not currently expose an operation for removing the exact item previously shown for confirmation. This blocks Empty Trash in Files and the dock (T2885, T2884).

For example, a second Files window can put an item back while a confirmation is open. An unrelated item with the same name must remain untouched. Check what the file library can guarantee for a folder and its entries too.

Start with a review of what is needed and tell Apps the supported scope. Use generated items only. Any permanent action in the app waits for the design and the owner’s choice.

## Done when

- [ ] Agree with Apps on the smallest operation that can remove a confirmed Trash item without following a link, crossing volumes or taking a replacement.
- [ ] Check success and refusal with generated files and folders on both Linux architectures. Report partial work and preserve anything that was not confirmed.
