---
id: D219
title: An app gets one bounded last moment as its process ends, and must be correct without it
status: decided
date: 2026-12-22
decided_by: kit coordinator
supersedes: []
superseded_by: []
refined_by: []
refines: [D501]
specs:
  - kit/docs/app-structure.md
  - specs/13-app-framework.md
---

# D219: One bounded last moment as an app's process ends

An app built on the framework is told once that its process is about to end, with why, and has
at most 200 ms to finish what it holds. An app must be correct without that moment: it writes as
the person works, and the event only shortens what a crash would lose.

**Status:** decided on 2026-12-22 by the kit coordinator, as its own design (task T432). The
owner was told the rule the same day and may change it; nothing here is the owner's word. It
serves [D501](D501-restoring-work-in-apps.md), which is the owner's. The apps coordinator, whose apps are its first users, was asked for
objections before it landed and had not answered when it did.

## Context

D501 asks that an app can be updated or restarted without the person losing anything: working
state is kept in the app's database as the person works.

Measured before this decision (task T432), an app got nothing at all when its process ended:

- The renderer ends the process itself once the last window has closed or the app has quit. No
  code of the app runs after that: not its exit handlers, not a pending timer.
- With the app's code on its own thread, a request to end from the system (the session ending,
  an update restarting the app, a terminal closing) killed the process within a few
  milliseconds, without a word to the app.
- So a write that an app holds back on purpose for a moment, such as a draft saved a little
  after the last key, was lost at every close. The canvas left its control socket's file behind
  for the same reason.

D501 also needs an app to tell a closed window from a quit, since the two say different things
about what to bring back.

## Options considered

1. **Nothing.** An app writes every change at once, always. The simplest rule, and the only one
   that is honest about a crash. It forbids any held write, which makes typing into a field cost
   a write to disk a key.
2. **An event with no bound.** The app is told and the process waits until it answers. An app
   that hangs then never quits, which breaks the rule that an app can never trap the person.
3. **An event with a bound.** The app is told once and the process ends when its handlers have
   finished or when the bound runs out, whichever comes first.

## The decision

Option 3, with the rule of option 1 kept as the rule for correctness.

- **The rule for an app:** rely on nothing at exit. A crash, a kill, a power cut and a failed
  start give no last moment, and an app that is correct only with the event is not correct.
- **The event:** `onClosing(handler)` runs each handler once when the app's last window is
  closed, when the app is asked to quit, and when the system asks it to end. The handler gets
  the reason: `closed`, `quit` or `ended`.
- **The bound:** 200 ms from the event. The window is hidden at once, so the person does not
  see the wait. A handler that is late is named in one line of the app's log and the process
  ends anyway. A second request to end, or a kill, ends it at once.

## Why

- A held write is worth having: it is what keeps typing cheap. The event makes the common exits
  lose nothing, while the rule keeps the uncommon ones from being a correctness problem.
- A bound is the only form that keeps an app from holding its own exit, and with it a log out
  or an update. This follows the standing principle that an app can never trap the person and
  that the desktop takes priority.
- 200 ms is a choice, not a measurement of need: long enough for one write to a local database,
  short enough that a quit still feels immediate with the window already hidden. It is one
  constant and can be changed.
- The three reasons are what D501 needs to tell a closed window from a quit and from a restart
  by the system.

## What it costs, and what is accepted

- Up to 200 ms more before the process is gone when a handler is slow. In one arrangement (the
  app's code on the drawing thread, with a handler that never returns) the process is ended
  from another thread about 300 ms after the bound, so about half a second in all.
- A close of the last window is treated as a quit, so that the window is hidden rather than
  destroyed for the wait. This is right while an app has one window, and must change when an
  app can have several: the code says so where it does this.
- No event on macOS when the session ends (a log out, a restart, a shut down). That is task
  T445.
- The framework catches the three signals that ask a process to end. An app started with one
  of them ignored is still ended by it, as it was before: the JavaScript runtime resets an
  inherited ignore before any of our code runs.

## Links

- [kit/docs/app-structure.md](../kit/docs/app-structure.md), "When the process ends": the rule,
  the table of exits that give the event and those that do not, and a controller that flushes a
  held write.
- [D501](D501-restoring-work-in-apps.md): restoring apps, windows and unfinished work.
- Tasks T432 (this work) and T445 (the macOS session end).
