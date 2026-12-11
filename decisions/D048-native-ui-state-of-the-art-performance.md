---
id: D48
title: The UI system is native, with state-of-the-art performance
status: decided
date: 2026-12-10
decided_by: owner
supersedes: []
superseded_by: []
refined_by: []
specs:
  - specs/02-desktop-environment.md
---

# D48: The UI system is native, with state-of-the-art performance

The UI system must be native, with state-of-the-art performance in app start time, memory use and runtime speed. A web renderer is not wanted.

**Status:** decided on 2026-12-10 by the owner.

## Context

Several candidates under evaluation bring web technology with them to different degrees. Dioxus Native draws through an engine built on the web's model: an HTML-style element tree styled with CSS, using the CSS engine from Firefox, though with no JavaScript engine and no webview. Running TypeScript apps (D43, D44) adds a JavaScript runtime to each app. The owner asked whether one of the candidates used a web renderer, and then stated this requirement.

## Options considered

- **Accept a web-model engine** for its familiar styling and good hot reload.
- **Native widgets with measured performance as a selection criterion (chosen).**

## Why

The owner stated this as a requirement: a native UI system, state of the art in start time, memory use and runtime performance. No further reason was given.

## Costs and accepted consequences

- It ranks alongside D41. The two can pull in opposite directions: the candidates with the best React-like experience and hot reload are the heaviest, and the lightest candidate has the weakest developer experience.
- Every candidate must be measured the same way on a quiet machine: cold start to first frame, memory for one app and for each additional app, binary size, and CPU per frame (Q67). The first proofs measured different things under heavy load, so their numbers cannot yet decide the choice.
- GPU rendering speed of the candidates cannot be measured on the development machine available today (Q66).

## Supersedes and superseded by

Constrains D41, D43, D44 and D47. The framework choice itself remains open (Q4).

## Where the detail lives

- [specs/02-desktop-environment.md](../specs/02-desktop-environment.md), section 10
- [specs/open-questions.md](../specs/open-questions.md), Q4, Q66 and Q67
