---
id: T108
title: Background apps always show: the indicator and the list of what runs (D85)
status: queued
owner: kit coordinator
area: kit
created: 2026-12-18
updated: 2026-12-18T02:43Z
---

## Goal

D85 (owner, 2026-12-17): "Apps cannot run fully in the background without some indicator to the user. That will most likely be a status bar icon at the very least. A user can never be surprised of 'oh there were 10 apps starting at login and running in the background'."

First a design put to the owner (Q200):
- what counts as running in the background (an app with no window, an app's helper, something started at login, an agent),
- what the indicator is and where it sits in the menu bar (D80),
- what the user can do from it (see what it is, stop it, stop it starting at login),
- and how the system knows (apps run in containers, so the app model in spec 03 can tell which processes belong to which app).

The app model is the OS coordinator's: the design is agreed with it.

For when the shell is built (D66); the design can come earlier.

## Done when

- [ ] A design put to the owner (Q200), agreed with the OS coordinator where it touches the app model.
- [ ] In the shell: an app running with no window shows its indicator, and nothing starts at login without appearing in one place the user can see and change; a check holds both.
- [ ] Checked by the coordinator and on main.

## Log

- 2026-12-18T00:26Z The owner, 2026-12-17, of the guiding principles: "Actually yeah, all of these are meant more for the OS coordinator."
  - The principle, its open question and the design put to the owner go to the OS coordinator (T114).
  - This task is narrowed to what is built in the compositor, the shell and the app framework, following that design; its first Done-when item (the design or proposal put to the owner) moves to T114.
- 2026-12-18T02:43Z From the OS coordinator (D173, 2026-12-18): an app runs with no window only if it shows a status icon;
  - starting at sign-in is an API with a system dialog at that moment, default no. Still open (Q200): whose icon it is, the app's own item or the system's indicator.
