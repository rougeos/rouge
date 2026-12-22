---
id: T539
title: Sidebar: the scroll fade in every sidebar
status: in-progress
owner: scroll bar agent
area: kit
created: 2026-12-22
updated: 2026-12-22T17:23Z
---

## Goal

The owner, 2026-12-22, in T298's thread:

"Let the app coordinator know that we should scrollfade in all sidebars."

The library's part: the scroll fade (the list fading out at the top and bottom of its scroll area, with the two values settled in T298) becomes the Sidebar's own behaviour, with no prop to ask for it, so that every app gets it by updating.

What it meets, from the agent's reading: today the fade is a prop, off by default, on in no real app. Turning it on moves the list onto the panel's lines and assumes the caller gives no padding above the list, so the Sidebar must take that padding over. About 30 entries draw a Sidebar, roughly 120 pictures.

One thing is the owner's own: in the Tasks app the sidebar's first row is aligned with the first row of the task list (T150, at the owner's request). That alignment is kept; if the fade cannot keep it, the two are shown to the owner before anything lands.

The canvas's own list and the Messages prototype do not use the Sidebar; a fade there is said, not built here.

## Done when

- [ ] The fade is the Sidebar's behaviour; the prop is gone; a caller's own top padding is taken over by the Sidebar
- [ ] The Tasks app's first-row alignment (T150) holds, shown by its check
- [ ] A design round with the owner on the Tasks app and the Files prototype with the fade, before the checks
- [ ] Pictures and the behaviour checks that read sidebar positions brought to the new values, each argued; changes.md; the apps coordinator told

## Log

- 2026-12-22T17:23Z started
- 2026-12-22T17:23Z Started on branch kit/t539-fade-default from main at 1574610a. First step: counting which entries and apps draw a Sidebar and how far each one's first row moves, for the coordinator before any picture changes.
