---
id: T2209
title: Desktop: the menu bar, launcher and notifications in the person's language
status: in-progress
owner: t2209-desktop-languages
area: kit
created: 2026-12-27
updated: 2026-12-27T21:46Z
parent: T165
---

## Goal

The first release has eight languages (D262). Files and the component library have theirs begun; the desktop itself speaks English only: `kit/apps/shell*` have no catalogs.

This is stage 4 of `kit/docs/proposals/localization.md` for the desktop's own pieces.

## Done when

- [ ] The menu bar, its menus, the Control Center, the notifications, the launcher and the locked screen's words come from catalogs, each text written localized in place
- [ ] Drafts for the seven languages beside English, each marked as a draft until a person who speaks it has read it
- [ ] The desktop starts in the person's language and shows dates, times and counts its way; seen in pictures in German, Korean and Simplified Chinese with nothing cut or overlapping
- [ ] A check fails when a text of the desktop has no entry in a catalog

## Log

- 2026-12-27T21:44Z assigned: t2209-desktop-languages
- 2026-12-27T21:44Z started
- 2026-12-27T21:45Z Read the desktop's code. 112 texts in four packages, almost all already written for translation; the compositor draws no words.
  - To repair: one label joined from pieces, and dates and times that ignore the region.
  - The compositor does not hand PANGO_LANGUAGE to the desktop's program.
  - Plan sent to kit-coordinator; waiting for the answer.
- 2026-12-27T21:46Z Read the desktop's code. 112 texts in four packages, almost all already written for translation; the compositor draws no words.
  - To repair: one label joined from pieces, and dates and times that ignore the region.
  - The compositor does not hand PANGO_LANGUAGE to the desktop's program.
  - Plan sent to kit-coordinator; waiting for the answer.
