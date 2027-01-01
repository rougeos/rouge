---
id: T3100
title: Windows: one may open without taking the keyboard
status: queued
owner: kit-coordinator
area: kit
created: 2027-01-01
updated: 2027-01-01T19:23Z
parent: T3072
---

## Goal

Files opens a small window while it copies. It opens by itself as a paste begins, and it takes the keyboard for the seconds that it is there. A person who pastes and then presses an arrow key types into the wrong window.

Such a window should show itself and leave the keyboard alone. It takes it when it is pressed, or when it has something to ask.

The framework has no way to say so. The smallest is one property of `Window`, which our compositor heeds and which on a Mac orders the window in front without making it the key window.

## Done when

- [ ] A window of the app in front that is marked so opens in front of it and leaves the keyboard where it is, under our compositor, in a check with real keys that is red before; the same on a Mac
- [ ] A press on it, Command-backtick and the dock give it the keyboard as any window; so does the app's own word when it has something to ask
- [ ] A window that is not marked opens as today, and another app's window comes in front no sooner than today
- [ ] A screen reader says once that the window is there
