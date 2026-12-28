---
id: T2382
title: Files — Edit the selected name in IconGrid and List
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-28
updated: 2026-12-28T13:00Z
parent: T775
---

## Goal

Files can edit a selected name in Table today (T634). In Large Icons or a column, select Lake.jpg and press Return. The field should open on that name and let the person change it without leaving the view.

IconGrid at d5282ec21 and the current List have no way to give a row or tile the editor that Table accepts. Keep extension handling, conflicts and writes with Files. Kit owns the field, selection, focus and scrolling.

## Done when

- [ ] Give Apps a supported way to edit one name in IconGrid and List. Show an error beside the same item and select the requested part of the name.
- [ ] Check Return, Escape, focus after a rename and the edited item moving or disappearing. Keep other users of both controls unchanged.
