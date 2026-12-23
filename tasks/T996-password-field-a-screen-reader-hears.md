---
id: T996
title: Password field: a screen reader hears that a character was typed
status: in-progress
owner: t298-bar-pictures
area: kit
created: 2026-12-23
updated: 2026-12-23T19:32Z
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
