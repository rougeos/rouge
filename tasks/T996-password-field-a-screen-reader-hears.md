---
id: T996
title: Password field: a screen reader hears that a character was typed
status: in-progress
owner: t298-bar-pictures
area: kit
created: 2026-12-23
updated: 2026-12-23T19:33Z
---

## Goal

A person who uses a screen reader hears nothing while they type a password: neither that a key was taken, nor how many characters the field holds. The lock screen's field is the first one they meet.

The letters themselves are never told to a reader, and that stays so. What is missing is one dot for each letter, as other systems tell it.

Read in the code on 2026-12-23 (T984), not yet tried: on Linux the renderer can tell a dot a letter, but it is never given the field's text. macOS has not been looked at.

## Done when

- [ ] On Linux, a reader is told one dot for each character of a password field, and each change of their number, on the lock screen too
- [ ] A check reads the whole accessibility tree and its events while a password is typed, and finds no letter of it
- [ ] macOS is looked at, and does the same or has its own task

## Log

- 2026-12-23T19:32Z started
- 2026-12-23T19:33Z Whether other systems tell the number of characters, read in public sources before anything is built: yes, one mask character for each character typed, and never the letters.
  - GTK: an entry with hidden text once gave a reader an empty string; that was reported as a fault and changed to give the masked text (bugzilla.gnome.org 681591, fixed).
  - Safari on macOS: the value of a password field is its mask characters, and a maintainer refused an empty string in its place, asking for a mask as long as the input (bugs.webkit.org 248717).
  - Chromium: "if the user types hunter2 we expose *******" on the systems other than macOS (codereview.chromium.org 2934993002).
  - The German federal accessibility handbook asks for it: the value is not told while it is masked, and a string of black dots, as long as the input, is told in its place (its requirement 615).
  - Not found in Apple's or Microsoft's own documentation: only that a field says it is protected.
  - What it gives away is the length, which the dots on the screen show already.
