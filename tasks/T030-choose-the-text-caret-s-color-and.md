---
id: T030
title: Choose: the text caret's color, and whether it fades in
status: done
owner: kit coordinator
area: kit
created: 2026-12-16
updated: 2026-12-17T01:49Z
parent: T023
---

## Goal

macOS draws the caret in the accent color and fades it in over 250 ms when a field takes the focus. Ours is the text color and appears at once. (Q90)

**Where to look:** the canvas, Components/Text input, "Text caret".


## Choice

One point left on the caret.

When a field takes the keyboard focus, should the caret appear at once (the option you picked), or fade in over 250 ms as macOS does (your note said to match macOS for the behavior)?

The accent color and the macOS height are recorded and being built (T048).

1. Appear at once
2. Fade in over 250 ms, as macOS

Lean: 2

## Answer

- 2026-12-17T01:49Z option 1: Appear at once; Are you sure macOS fades the first appear on focus? That's not what it looks like to me.

## Log

- 2026-12-16T23:33Z blocked: waiting for the owner's choice
- 2026-12-17T01:01Z choice: What color is the text caret, and does it fade in when a field takes the focus? (Q90)
- 2026-12-17T01:47Z answered: option 1 (The accent color, appearing at once); Let's match macos for the behavior, and let's also match macOS for height. Or caret might be a little too tall right now.
- 2026-12-17T01:48Z asked: One point left on the caret.
  - When a field takes the keyboard focus, should the caret appear at once (the option you picked), or fade in over 250 ms as macOS does (your note said to match macOS for the behavior)?
  - The accent color and the macOS height are recorded and being built (T048). (1: Appear at once; 2: Fade in over 250 ms, as macOS)
- 2026-12-17T01:49Z answered: option 1 (Appear at once); Are you sure macOS fades the first appear on focus? That's not what it looks like to me.
- 2026-12-17T01:49Z done

## Result

The owner: the accent color, macOS's height, appearing at once on focus.

Recorded in D62 (two refinements); the work is T048, which also measures again whether macOS fades the caret in on focus, since the owner doubts it.
