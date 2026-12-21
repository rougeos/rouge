---
id: T317
title: Text fields: spell checking turned on
status: in-progress
owner: spell checking agent
area: kit
created: 2026-12-21
updated: 2026-12-21T09:39Z
---

## Goal

Found on 2026-12-21 while answering the owner's questions about autocorrect (T314): our text fields check no spelling at all today, on Linux or on macOS. The renderer's field checks only when it is built with spell checking asked for, which is off by default, and our backend never asks. So the owner's decision D211 ("spell checking on now") put the checker in the module, and nothing uses it.

Text fields that hold prose check spelling: a misspelled word is marked as the platform marks it, on our OS by the checker in the module (D211) and on macOS by the system's.

A field says whether it is checked with a prop; the default follows the kind of field (on for prose; off for passwords, search, code, and single-token fields such as an email address, a URL or a user name).

## Done when

- [ ] A prop on the text fields (a predicate, named by kit/docs/component-style.md's rules), through core and the protocol to the backend, with the defaults per kind of field; nothing of the renderer in what a developer writes
- [ ] Checks: a misspelled word is marked and a right one is not, in a prose field; no mark in a password, search or code field; the mark is in the inspect tree or a picture; on the image's module too (the dictionaries the image carries)
- [ ] What a person can do with a marked word today (suggestions, learn a word) stated, and what is missing proposed as a next stage
- [ ] Checked by the coordinator on main, in the canvas on macOS and on the image

## Log

- 2026-12-21T09:39Z started
