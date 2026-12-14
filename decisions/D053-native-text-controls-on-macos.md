---
id: D53
title: On macOS, text handling uses the platform's native controls
status: decided
date: 2026-12-14
decided_by: owner
supersedes: []
superseded_by: []
refined_by: []
specs:
  - specs/02-desktop-environment.md
  - specs/11-ui-framework-survey.md
---

# D53: On macOS, text handling uses the platform's native controls

For apps built with our framework and run on macOS, text handling must at least use the platform's own underlying text controls, so that operating-system features that look for text fields work.

**Status:** decided on 2026-12-14 by the owner.

## Context

D50 asks for a framework that can also target macOS and Windows. Q72 asked whether an app should then look like our platform, with the framework drawing everything itself, or like the host, with the framework mapping onto the host's controls. Most of the Rust candidates draw everything themselves, text fields included.

## Options considered

- **Draw everything, text fields included.** One look and one behaviour everywhere; the operating system sees a canvas unless the framework implements the platform's text-input and accessibility interfaces itself.
- **Map every control onto the host's own.** Apps feel native everywhere; each platform needs a full backend.
- **At least text handling on the host's own controls (chosen as the minimum).** The rest of the interface may be drawn by the framework.

## Why

The owner's reason: "I think I want something that at least uses the native underlying controls for text handling on mac, otherwise a lot of this (like dictation, siri, and so on) won't work at all as the OS won't be able to find text fields." 

## Costs and accepted consequences

- Frameworks that draw their own text fields on macOS are marked down, or need a native text field embedded in their surface, which is known to be hard to get right (focus, scrolling, clipping, styling).
- Text fields on macOS will look and behave like the host's to some degree, so our style cannot be identical on every platform.
- Not settled by this decision: whether a self-drawn field that fully implements macOS's text-input and accessibility interfaces would meet the intent; what the equivalent requirement is on Windows; and how the rest of the interface should look on other platforms (Q72).

## Supersedes and superseded by

Partly answers Q72. Narrows D50.

## Where the detail lives

- [specs/02-desktop-environment.md](../specs/02-desktop-environment.md), section 10.12
- [specs/11-ui-framework-survey.md](../specs/11-ui-framework-survey.md)
- [specs/open-questions.md](../specs/open-questions.md), Q4 and Q72
