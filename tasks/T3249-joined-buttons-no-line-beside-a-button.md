---
id: T3249
title: Joined buttons: no line beside a button that is pressed or open
status: queued
owner: kit-coordinator
area: kit
created: 2027-01-02
updated: 2027-01-02T11:21Z
parent: T2058
---

## Goal

In a group of joined buttons, no line should show beside the button that is pressed.

The owner, 2027-01-02, on Cosmos' preview (T2058): "Grouped buttons shouldn't show separators when pressed (around the pressed button). This must be a core Kit issue."

The library means to hide them (T157), so this is a fault. To see it: kit/t2058-cosmos-2, Prototypes/Cosmos, Cosmos: Try it, tabs on top. Press Back, or the bookmark button or the bookmarks menu at the right end.

One cause is found by reading the code, not by a trial: joinedButtons.tsx learns that a member is open from the props of its direct child. A menu that keeps its own open state, or an element around it, does not tell, so the line stays while the menu is open. Whether a plain press shows the line too, and why, is not looked into.

## Done when

- [ ] No line beside a member while it is pressed, by pointer and by Space, also when the member is inside a tooltip or an element of the app's own
- [ ] No line beside a menu's button while its menu is open, also when the menu keeps that state itself
- [ ] Pictures of each in light and dark, on a window's bar and elsewhere

## Log

- 2027-01-02T11:21Z Seen by kit's coordinator. It is done in the library, for every joined button, together with T3242. Both cases are checked: a button whose menu is open, and a plain press.
