---
id: T2727
title: Text fields: an accent chosen by the desktop replaces the letter before it
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-30
updated: 2026-12-30T05:23Z
parent: T332
---

## Goal

The desktop will offer accents when a letter is held (T332, T2699). It replaces the letter by asking the field to delete it and to take the accented one.

Our own text fields ignore the first half, so "cafe" becomes "cafeé" and not "café". They also do not say what stands around the cursor, so the desktop could not know that the letter is there.

Other toolkits do both already (T2693). Until this is done, our own apps get no menu.

Smallest example: one text field with "cafe" typed; the desktop sends delete_surrounding_text(1, 0), commit_string("é") and done.

In ordinary windows the events come through winit, whose version here has no such event. The desktop's own panels have their own text input code in our fork of the renderer.

## Done when

- [ ] In a text field of ours, 'cafe' with the letter before the cursor deleted and é committed reads 'café', in a window and in a popup or a panel of the desktop
- [ ] The field tells the desktop the text around the cursor, and a password field tells nothing
- [ ] Checked on Linux, each check seen red without the change
