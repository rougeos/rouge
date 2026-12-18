---
id: D75
title: Localization is a design goal of the app framework
status: decided
date: 2026-12-15
decided_by: owner
supersedes: []
superseded_by: []
refined_by: [D95]
specs:
  - specs/13-app-framework.md
---

# D75: Localization is a design goal of the app framework

The app framework makes it easy to build an app in several languages and for several regions: translated text, and the formats that differ between countries. It is a goal of the framework's design, not a later addition.

**Status:** decided on 2026-12-15 by the owner, as a design goal. How it is met is not designed (Q86).

## Context

The owner had asked from the start that the framework handle text in every script (D42), and on the same day made localization across many languages a goal for the OS as a whole (D154). This decision is the framework's share of it, given to the desktop session directly.

## The decision, in the owner's words

> "one design goal to add to the framework is make it easy to have localization, to have multiple languages, multiple internationals, formats, and everything."

## Options considered, and why

The owner stated the goal and gave no reason with it. No options were compared.

## What it asks of the framework

The orchestrator's reading of the goal, to be turned into a design (Q86). None of this is the owner's wording.

- **Text an app shows goes through a translation layer in both interfaces,** React and Rust, with one catalog format shared by the two, so a component moved from one to the other keeps its translations (D58). Plurals, gender and other grammatical variation are part of the message format.
- **Formats follow the user's region, separately from their language:** dates, times, numbers, currencies, units, lists, relative times, sorting and the first day of the week. The two interfaces must give the same result for the same input.
- **Layout mirrors for right-to-left languages.** Styling uses start and end, not left and right, and the component library is built that way from now.
- **The component library ships no fixed English text,** and its rules that are specific to English (title case for labels, D63 as refined) are rules of the English translation.
- **Easy means little ceremony and early errors:** a missing or misused message is found while writing or building, with the same autocomplete and checking the owner asked for in styling (D57); the canvas (D61) can show any entry in any language, in a right-to-left layout and with lengthened text.
- **The language and region come from the OS on our platform** and from the host elsewhere; a change applies to running apps.

## Costs and accepted consequences

- Components written so far use fixed text and physical directions in places; they are changed now, while there are few.
- Locale data and a message formatter are added to the framework; their size and where they live (the Node side, the Rust core, or both) are part of the design.
- Which languages exist, who translates and what ships in the image are the OS's questions (Q153), not settled here.

## Supersedes and superseded by

Nothing. The framework's part of D154.

## Where the detail lives

[specs/13-app-framework.md](../specs/13-app-framework.md) section 1; the design is Q86.
