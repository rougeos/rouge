---
id: D41
title: The UI framework is React-like, with UI in code and data driving the UI
status: refined
date: 2026-12-10
decided_by: owner
supersedes: []
superseded_by: []
refined_by: [D43, D44, D45, D48, D258, D259, D501]
specs:
  - specs/10-reactive-data.md
  - specs/02-desktop-environment.md
---

# D41: The UI framework is React-like, with UI in code and data driving the UI

The UI framework for the shell and first-party apps gives a developer experience as close to React as possible: reactive throughout, UI written in code with no separate UI language, and the UI as a function of data. An Elm-style architecture is acceptable if it is easier. A SQLite database must be able to drive the UI reactively, with no separate state-management layer.

**Status:** refined on 2026-12-10 by the owner. Refined by D43, D44, D45, D48.

**Clarified by the owner on 2026-12-21 (T391, T392).** Most first-party apps should follow this model. The UI may reuse query results and keep temporary drafts. The aim is to avoid maintaining another writable copy of the database in memory. Apps written in languages other than JavaScript need robust schema and migration tools comparable to Drizzle. The owner left open which tools to share through Kit as multiple apps adopt them.

**Refined on 2026-12-21 by [D501](D501-restoring-work-in-apps.md).** A message draft is unfinished work and must survive reopening. Derive progress, including onboarding, from saved facts. A transient interaction such as an open dropdown stays local.

## Context

The first desktop analysis compared about a dozen Rust UI toolkits on rendering, text, accessibility, licence and maintenance, and narrowed them to two: our own kit on Masonry, and Slint. It did not weigh the programming model, because no requirement for it had been stated.

The owner then stated one. It applies even though most of the code will be written by coding agents.

## Options considered

- **No requirement on the programming model.** Choose on rendering, text and accessibility alone. This is what the first analysis did.
- **A declarative UI language separate from code,** as Slint uses. Mature and stable, but ruled out by this decision.
- **Retained widgets with message passing,** as Olo uses. Not React-like.
- **React-like, UI in code (chosen),** with the Elm architecture as an acceptable variant.

## Why

This is a preference of the owner's, based on experience. The owner has built a desktop application in which an in-process SQLite database drives a React UI directly through live queries, with no separate state-management library, and wants first-party apps here to be built the same way. No further reason was given, and none is invented here.

## Costs and accepted consequences

- Slint is ruled out, although it was the most mature candidate, because its UI is written in a separate language.
- The remaining Rust candidates are younger: Xilem on Masonry, GPUI and Dioxus Native. All are pre-1.0.
- The reactive data layer (live queries over SQLite, with rows kept by identity) is ours to build in any of them. Each proof built one in roughly 450 to 500 lines.
- Which framework meets this best is still open (Q4).

## Supersedes and superseded by

Supersedes the first analysis's shortlist of Masonry and Slint. Refined by D43 to D45 (TypeScript app code) and constrained by D48 (native, state-of-the-art performance).

## Where the detail lives

- [specs/10-reactive-data.md](../specs/10-reactive-data.md), the pattern to reproduce
- [specs/02-desktop-environment.md](../specs/02-desktop-environment.md), sections 3 and 10
