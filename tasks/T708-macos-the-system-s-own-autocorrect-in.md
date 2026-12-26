---
id: T708
title: macOS: the system's own autocorrect in our text fields
status: queued
owner: coordinator
area: kit
created: 2026-12-23
updated: 2026-12-23T09:59Z
---

## Goal

On a Mac, our text fields correct a slip the way the Mac's own text fields do, with Apple's own correction, as D216 decides.

Today nothing is corrected on a Mac outside one canvas entry: the renderer has no correction there. On our own system the rule of T343 is at work.

Later work: it makes an existing part better and unblocks nobody. It waits until an app of ours ships on macOS.

## Done when

- [ ] On macOS, a slip typed in a text area is corrected by the system's own correction, with its language and its on/off setting; Undo and Backspace right after give the typed word back
- [ ] The same fields are left alone as on our system: secure, search, and any set to check only or off
