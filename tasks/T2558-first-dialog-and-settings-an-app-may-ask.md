---
id: T2558
title: First dialog and Settings: an app may ask whether it is really you (D475)
status: in-progress
owner: t2530-word
area: kit
created: 2026-12-29
updated: 2026-12-29T07:41Z
parent: T2530
---

## Goal

Every app may ask whether it is really you, before it shows or does something of yours. The owner decided (D475) that this is one more ordinary permission: it is in the dialog of an app's first start, on by default, and is changed later in Settings.

The base system has its half ready. The dialog has to know the word before the image asks it: a word that it does not know is left out and kept as a no.

## Done when

- [ ] The first dialog, and the one at an update, show the row with a label, a glyph and its switch on
- [ ] Settings shows it among the app's permissions and changes it
- [ ] os-coordinator is told of the commit, so that the image may ask it

## Log

- 2026-12-29T07:39Z started
- 2026-12-29T07:41Z b5daa610d8 pushed (dialog row, library word, drafts, checks). Local node tests pass; both new unit checks seen to fail with the word left out. Questions part and four pictures: hosted jobs gh-52474909279 (arm64), gh-52474930286 (x86_64).
