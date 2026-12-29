---
id: T2558
title: First dialog and Settings: an app may ask whether it is really you (D475)
status: done
owner: kit-coordinator
area: kit
created: 2026-12-29
updated: 2026-12-29T09:52Z
parent: T2530
---

## Goal

Every app may ask whether it is really you, before it shows or does something of yours. The owner decided (D475) that this is one more ordinary permission: it is in the dialog of an app's first start, on by default, and is changed later in Settings.

The base system has its half ready. The dialog has to know the word before the image asks it: a word that it does not know is left out and kept as a no.

## Done when

- [x] The first dialog, and the one at an update, show the row with a label, a glyph and its switch on
- [x] Settings shows it among the app's permissions and changes it
- [x] os-coordinator is told of the commit, so that the image may ask it

## Log

- 2026-12-29T07:39Z started
- 2026-12-29T07:41Z b5daa610d8 pushed (dialog row, library word, drafts, checks). Local node tests pass; both new unit checks seen to fail with the word left out. Questions part and four pictures: hosted jobs gh-52474909279 (arm64), gh-52474930286 (x86_64).
- 2026-12-29T07:55Z Hosted: gh-52474909279 (arm64) and gh-52474930286 (x86_64), questions part 60 pass 0 fail 0 unjudged each, four pictures each; looked at four of the eight. The row fits on one line. Settings' switch is the apps coordinator's (kit-coordinator); the library half is in b5daa610d8. os-coordinator not yet told.
- 2026-12-29T07:55Z checked: The first dialog, and the one at an update, show the row with a label, a glyph and its switch on
- 2026-12-29T07:56Z assigned: kit-coordinator
- 2026-12-29T07:56Z The dialog's half is joined into the 70th build: the row "Ask you to confirm it’s you", on by default, with the app's reason under it. Looked at in light over a bright window; 60 checks on each processor type.
  - The switch in Settings is made by the apps' coordinator and comes with the next build; the image asks the question only after both.
- 2026-12-29T08:15Z Settings' half (T2559) is joined into the 70th build too, so the dialog, Settings and Software come together. The base may ask the question in the image that carries it.
- 2026-12-29T09:52Z checked: Settings shows it among the app's permissions and changes it
- 2026-12-29T09:52Z checked: os-coordinator is told of the commit, so that the image may ask it
- 2026-12-29T09:52Z done

## Result

On main with the 70th build. The first dialog and Settings have the row Ask you to confirm it's you; the OS side is told that the image may allow the question.
