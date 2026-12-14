---
id: D55
title: On our platform, controls and accessibility are built by us, not inherited
status: decided
date: 2026-12-14
decided_by: owner
supersedes: []
superseded_by: []
refined_by: []
specs:
  - specs/02-desktop-environment.md
---

# D55: On our platform, controls and accessibility are built by us, not inherited

On our own OS, whether a framework uses existing native controls or the existing accessibility stack is not a selection criterion. We build those pieces ourselves.

**Status:** decided on 2026-12-14 by the owner.

## Context

D53 requires the platform's own text controls on macOS, so that system features find text fields. The same question arises on Linux, where "native controls" would mean GTK's or Qt's, and where several candidates scored well for inheriting GTK's accessibility tree. The owner answered it for our platform.

## Options considered

- **Apply the macOS rule everywhere:** use each platform's existing controls, GTK's on Linux.
- **On our platform, we are the vendor (chosen):** the controls, the text handling and the route by which assistive tools and agents reach apps are ours to design.

## Why

The owner's words: "On linux, the accessibility/native controls doesn't really matter, since we'll be building all that from scratch anyway." This follows from D49: we are the platform vendor.

## Costs and accepted consequences

- Candidates are no longer credited on Linux for inheriting GTK's accessibility or controls, nor marked down for lacking them, as long as the framework lets us build them.
- Accessibility as an outcome is still required (D42, D51). What changes is who builds it: the work of a complete accessibility tree, a screen reader path and agent access on our platform is ours, and it is large.
- This is the orchestrator's reading of a short statement: it is taken to cover how accessibility is delivered on our platform, not to drop accessibility as a requirement.

## Supersedes and superseded by

Supersedes nothing. Complements D53 (macOS) and follows from D49.

## Where the detail lives

- [specs/02-desktop-environment.md](../specs/02-desktop-environment.md), sections 10.12 to 10.17
- [specs/open-questions.md](../specs/open-questions.md), Q4
