---
id: D74
title: An app built with the framework keeps our look on every platform, for now
status: decided
date: 2026-12-15
decided_by: owner
supersedes: []
superseded_by: []
refined_by: []
specs:
  - specs/13-app-framework.md
  - specs/02-desktop-environment.md
---

# D74: An app built with the framework keeps our look on every platform, for now

On macOS and Windows an app built with the framework looks as it does on our OS: the framework draws its own controls there too. For now.

**Status:** decided on 2026-12-15 by the owner, for now. Answers Q72.

## Context

D50 asks that an app can target macOS and Windows from the same code. Q72 asked whether such an app should carry our look, with the framework drawing everything, or the host's, with the framework mapping onto each platform's own controls. D53 and D56 already require the platform's own text input and accessibility on macOS, whatever draws the controls. The owner had also raised a different renderer on macOS (Native Shell, which uses AppKit's controls) as a possibility (D58).

## Options considered

- **Our look everywhere (chosen, for now):** one design, one set of components, the same pixels on every platform; text input and accessibility bridged to the platform.
- **The host's look:** each platform's own controls. Native by construction, at the price of a second and third design of every component and behaviour that differs by platform.

## Why

The owner's answer: "We keep our look for now." No further reason was given. macOS compatibility as a whole comes later (D56 as refined), so nothing is built on this yet.

## Costs and accepted consequences

- On macOS our controls will sit beside the system's; where they must not differ (text input, dictation, accessibility: D53, D56) the platform's own machinery is used underneath.
- A second renderer on macOS stays possible (D58) and would reopen this.

## Supersedes and superseded by

Nothing. Completes the answer D53 began.

## Where the detail lives

[specs/13-app-framework.md](../specs/13-app-framework.md); spec 02 section 10.
