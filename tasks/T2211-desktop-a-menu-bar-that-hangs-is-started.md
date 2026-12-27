---
id: T2211
title: Desktop: a menu bar that hangs is started again
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-27
updated: 2026-12-27T21:43Z
---

## Goal

If the desktop's own program crashes it comes back. If it hangs, the menu bar, the launcher and the notifications stay stuck until the person signs out.

The step is written and not built: `kit/docs/proposals/desktop-program.md`, "The order", step 4.

## Done when

- [ ] A desktop's program whose drawing thread has not answered for a set time is ended and started again, and the menu bar and launcher are back; the time is measured and written down
- [ ] Never while it works: a slow start, a sleep, a debugger's stop and a loaded computer end nothing
- [ ] A check that stops the thread, seen failing first
