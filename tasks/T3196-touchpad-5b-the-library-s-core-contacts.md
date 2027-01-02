---
id: T3196
title: Touchpad 5b: the library's core: contacts, the pointer and scrolling both ways
status: in-progress
owner: kit-coordinator
area: kit
created: 2027-01-02
updated: 2027-01-02T07:22Z
parent: T3194
---

## Goal

Our touchpad library makes a pointer, scrolling and gestures from the fingers on the pad.

- It follows each contact, decides what the fingers are doing, and moves the pointer with our own curve
- Two fingers scroll both ways at once. The stock library holds a stroke to one side until it has moved several millimeters, which is what makes a canvas feel stuck
- It is plain arithmetic: no device, no clock and no compositor, so a recorded trace gives the same answer everywhere

Design: desktop/compositor/docs/proposals/touchpad.md, sections 6.2 to 6.4. Taps, clicks and palms are a piece of their own.

## Done when

- [ ] The same trace gives the same events, to the bit, on both processors and on a Mac
- [ ] Two fingers moving diagonally scroll diagonally from the first step, with no side held, by traces at several angles
- [ ] The first contact after a lift says so on its own frame, so that a glide stops there
- [ ] Pointer, scroll, pinch, swipe with three and four fingers and hold each begin, go on and end cleanly as fingers are added and lifted

## Log

- 2027-01-02T07:22Z started
