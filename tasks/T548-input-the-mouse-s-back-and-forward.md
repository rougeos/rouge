---
id: T548
title: Input: the mouse's back and forward buttons, and a sideways swipe, as the Back and Forward commands
status: queued
owner: coordinator
area: kit
created: 2026-12-22
updated: 2026-12-22T17:02Z
---

## Goal

Found in the header navigation round (T545, 2026-12-22): an app cannot know that the person pressed the mouse's back or forward button, or swiped sideways with two fingers on a touchpad. Press and track events carry no button, and nothing in the protocol carries either.

So going back without the pointer is Command-[ and Command-] only.

Wanted: both reach an app as the standard Back and Forward commands, on our desktop and on macOS, so that an app declares the command once and gets the key, the button and the swipe.

The swipe is decided with the touchpad work (T271, T479): which gesture, and how it tells a sideways scroll from going back.

## Done when

- [ ] The mouse's back and forward buttons run the app's Back and Forward commands, with a check on Linux and macOS
- [ ] kit/docs/changes.md says what an app's author gets
