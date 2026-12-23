---
id: T639
title: TextInput — Select part of an initial value for Rename in Files
status: queued
owner: unassigned
area: kit
created: 2026-12-23
updated: 2026-12-23T06:11Z
parent: T634
---

## Goal

In Files, select Book list.txt and press Return. The name field should initially select Book list so typing replaces the name and preserves .txt.

TextInput can take focus in the dialog. It currently offers no initial selection range. This prevents keyboard rename in one typing step.

Files can choose the range for files, folders and dot names. Kit should apply it once and let the user change the selection normally.

## Done when

- [ ] Expose a supported initial selection in TextInput, including how to express ranges for Unicode names.
- [ ] Typing replaces just the selected part. Rerendering does not reset a selection the person changed. Tell Apps how to use it.
