---
id: D56
title: Accessibility on macOS is required of the framework
status: decided
date: 2026-12-15
decided_by: owner
supersedes: []
superseded_by: []
refined_by: []
specs:
  - specs/02-desktop-environment.md
  - specs/12-text-input-on-other-platforms.md
---

# D56: Accessibility on macOS is required of the framework

Apps built with our framework and run on macOS must have some degree of accessibility there. This is a requirement, not a goal to trade away.

**Status:** decided on 2026-12-15 by the owner.

## Context

D50 asks for a framework that also targets macOS and Windows. D42 and D51 require accessibility as an outcome. D55 says that on our own OS we build the accessibility pieces ourselves, so a candidate is not judged there on what it inherits. That left open how much accessibility is required on the other platforms, where we do not own the stack and the operating system's assistive technologies (VoiceOver, Voice Control, Full Keyboard Access, dictation) must be able to find and operate an app's controls.

The leading candidate draws its own controls. D53 already requires the platform's native controls for text on macOS. When the first native macOS test of that candidate was started, the owner stated this requirement.

## Options considered

- **Treat accessibility on other platforms as best effort.** Whatever the chosen framework exposes is accepted.
- **Require some degree of accessibility on macOS (chosen).** A framework that leaves macOS apps invisible to assistive technologies is not acceptable, however good it is otherwise.
- **Require parity with native AppKit apps.** Not asked for.

## Why

The owner's words: "Having some degree of accessibility on mac is a non negociable." No further reason was given.

## Costs and accepted consequences

- A candidate that cannot expose its interface to macOS accessibility is out, or needs that work done by us before it qualifies.
- With an upstream that takes no outside changes, any gap must be closable in our own layer or in a fork we maintain.
- Not settled by this decision: what degree is enough. The orchestrator's reading, to be confirmed by the owner once the test results are in: at the least, VoiceOver and Voice Control can find, read and operate every interactive element, and text fields work with the system's text services (which D53 covers). The equivalent requirement on Windows is also not settled.

## Refinement, 2026-12-15

The owner confirmed the orchestrator's reading of "some degree" (VoiceOver and Voice Control can find, read and operate every interactive element, and text fields work with the system's text services), and set its timing: "Yes, but not 100% necessary for now. We'll do an accessibility pass later once we start having apps. We will also need to do the Linux side at the same time." The owner also said, the same day, that macOS compatibility requirements come later. So the requirement stands as the bar for the framework on macOS, and the work is one accessibility pass covering macOS and Linux together, once there are apps.

## Supersedes and superseded by

Narrows D50. Complements D53 and D55.

## Where the detail lives

- [specs/02-desktop-environment.md](../specs/02-desktop-environment.md), section 10.12
- [specs/12-text-input-on-other-platforms.md](../specs/12-text-input-on-other-platforms.md)
- [specs/open-questions.md](../specs/open-questions.md), Q4 and Q72
