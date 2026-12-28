---
id: D559
title: Offer once to reopen windows after a confirmed Files crash
status: decided
date: 2026-12-27
decided_by: owner
supersedes: []
superseded_by: []
refined_by: []
refines: []
specs:
  - specs/16-files-app.md
---

# Offer once to reopen windows after a confirmed Files crash

When a person next opens Files after a confirmed Files crash, offer once to reopen the windows lost in that crash. If the cause of the exit is unknown, make no offer.

**Decided on 27 December 2026 by the owner in T1678.**

## Context and options

Two folders were open when Files stopped. The next launch could open them immediately, offer to reopen them once or start fresh. The same saved rows can be left by Quit, a session ending or an app crash.

## Why

An offer lets someone recover both folders without automatically opening a folder that may have caused the crash. The owner chose the offer and qualified it explicitly.

> Let's make sure we only offer this after legit crashes.

## Consequences

Files needs evidence of the crash tied to the run that owned the windows. An empty desktop restore request, an old database row or the absence of a clean exit cannot establish that. If evidence is missing, a person may miss a chance to recover a folder. Keep potentially recoverable records until both Files and the desktop have finished with them.

Keep explicitly closed windows closed. A background start must not consume the offer. An ordinary quit, sign-out, restart or forced close does not trigger it. A late desktop request and the person's answer must not open a window twice.

## Related decisions and specification

This supersedes no earlier decision. [D242](D242-apps-and-windows-come-back.md) governs desktop restore and prevents automatically relaunching a crashed app. [D524](D524-files-transfer-lifetime.md) covers interrupted transfers separately.

See [Window state](../specs/16-files-app.md#window-state).
