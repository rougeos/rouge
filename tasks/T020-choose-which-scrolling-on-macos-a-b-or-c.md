---
id: T020
title: Choose: which scrolling on macOS (A, B or C)
status: done
owner: kit coordinator
area: kit
created: 2026-12-16
updated: 2026-12-17T21:32Z
---

## Goal

In the canvas, Scrolling, "Scrolling: compare": A is all ours, B is the macOS glide with our bounce, C is all macOS. Which one feels right decides what ships on macOS (Q89).

## Choice

In the canvas, "Scrolling: compare": which list feels right on macOS? A native AppKit list is in its own small window beside them for reference (kit/apps/canvas/dev/open-appkit-ref).

1. A: all ours (our glide, now starting at macOS's speed, and our bounce; what Linux will get)
2. B: the macOS glide with our bounce
3. C: all macOS (no bounce at the ends)
4. D: ours, with the glide, stretch and return measured from a native Mac list

## Answer

- 2026-12-17T21:31Z option 4: D: ours, with the glide, stretch and return measured from a native Mac list

## Log

- 2026-12-16T22:45Z blocked: waiting for the owner's choice
- 2026-12-17T06:15Z asked: In the canvas, "Scrolling: compare": which list feels right on macOS? A native AppKit list is in its own small window beside them for reference (kit/apps/canvas/dev/open-appkit-ref).
  - (1: A: all ours (our glide, now starting at macOS's speed, and our bounce; what Linux will get); 2: B: the macOS glide with our bounce; 3: C: all macOS (no bounce at the ends); 4: D: ours, with the glide, stretch and return measured from a native Mac list)
- 2026-12-17T21:31Z answered: option 4 (D: ours, with the glide, stretch and return measured from a native Mac list)
- 2026-12-17T21:32Z done

## Result

The owner chose D (2026-12-17): our own scrolling with the glide, stretch and return of a native Mac list.

Recorded as a refinement of D62, in the design notes and spec 13; making it the default is T080. The Linux touchpad question it leaves is Q97.
