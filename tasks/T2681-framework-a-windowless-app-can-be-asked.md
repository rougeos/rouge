---
id: T2681
title: Framework: a windowless app can be asked to end, and says no while it has work
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-30
updated: 2026-12-30T01:27Z
---

## Goal

When memory is short, the system wants to close an app that has no window and nothing to do, such as Files after its last window is gone. Today it can only look whether the app has reported work, and an empty report does not prove that nothing is being saved (T2680).

The app itself should be asked. It says yes only when it has nothing under way, and from that moment starts nothing new; then it ends in its ordinary way, with its state saved. With work under way it says no and goes on.

## Done when

- [ ] The memory guard has one call to an app that answers at once: it ends now, or it has work under way
- [ ] After a yes no new work begins, and a start of the app in that moment is served by a new process and is not lost
- [ ] Work counts from its first moment, and not after a tenth of a second
- [ ] Only the system can ask it, and an app that gives no answer is left as it is
- [ ] Checked with work that begins while it is asked, a slow write and a start at the same time

## Log

- 2026-12-30T01:27Z Agreed with the base:
  - The desktop asks, not the memory guard: it knows which apps have no window. It asks all of them at once.
  - The guard says when memory is short, and waits for the desktop for a second at most before it pauses anything.
  - A no, or no answer, leaves the app as it is.
- 2026-12-30T01:27Z To check as well, asked by the base: a file dialog wanted in the very moment Files says yes, and one just after. Files is reached by its name on the bus there.
