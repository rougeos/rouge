---
id: T467
title: macOS: input held in order while the app answers (the rest of T444)
status: queued
owner: coordinator
area: kit
created: 2026-12-22
updated: 2026-12-22T10:39Z
---

## Goal

On macOS, input that arrives before the app has answered the input before it is not held yet (T444 holds it on our desktop only).

Why it was split off (coordinator, 2026-12-22): on macOS a key carries state the system keeps beside the event (the key-binding command, a direct commit, a composition's clauses), and a press may be read later through the application's current event (first click on an inactive window, a title-bar drag, a drag out). A held event must carry all of it to its replay, about 65 more lines in the renderer's macOS layer, none of it compiled yet, and composition is where a mistake shows as wrong text.

It waits until T444 has run on our desktop for a while, and starts from the notes in kit/docs/threads.md.

## Done when

- [ ] On the macOS test VM, against a 150 ms handler: a dead key then a letter gives the composed letter; an input method with marked text composes and commits the same text held and unheld; Option-Delete deletes a word; Return submits once.
- [ ] A click then at once a title-bar drag moves the window; a click on an inactive window follows the first-click rule exactly as unheld; a trackpad flick's glide is unchanged.
- [ ] The three back-to-back cases pass on macOS, and typing at 15 keys a second holds none.
- [ ] Checked by the coordinator and on main.
