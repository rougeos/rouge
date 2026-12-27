---
id: D94
title: Every component is written to one structure, and styled only through Tiwi components
status: decided
date: 2026-12-18
decided_by: owner
supersedes: []
superseded_by: []
refined_by: [D212]
specs:
  - specs/13-app-framework.md
---

# D94: Every component is written to one structure, and styled only through Tiwi components

Every component in the framework, its apps and its examples is written the same way: a props section, a style section and a component section, in that order; every element's look declared as a named Tiwi component and never as a class string in the JSX; booleans named as predicates; one component a file. The rules are in `kit/docs/component-style.md`, and existing code is converted to them.

**Status:** decided on 2026-12-18 by the owner. The conversion is in progress (task T161).

## Context

Styling as styled components with Tailwind classes, in TypeScript and in Rust, was decided on 2026-12-15 (D57, D65). The component library was then built with it, but not to one shape, and the apps and prototypes less so. Measured on 2026-12-18: in the library 13 of 17 component files declare Tiwi components (129 of them) while 54 elements take a class string in the JSX; in the apps and prototypes 34 of 66 files use Tiwi, with 235 Tiwi components against 520 class strings; and of the 15 code examples written for the owner to judge the developer experience, 2 used Tiwi. The examples called library components with props and arranged them with `$gap` and `$align` props, so a reader saw no styling at all.

The owner, on reading those examples: "Neither of the code examples use Tiwi. Have we not been using Tiwi at all? It was part of the design to have tiwi in both TSX in rust. Look at [the reference app] and [its working rules] to understand how I like to structure components, and update all of our components to match if needed." And then: "(As part of the work on component structure: add guidelines to agent.md if needed)".

The reference app is an application of the owner's, built with Tiwi on the web. The coordinator read its rules for components and several of its components, and wrote ours from them, leaving out what belongs to the web or to that app's own libraries.

## Options considered

- **Leave it as it is:** Tiwi where the author thought of it, class strings elsewhere, each file in its own shape.
- **One structure, taken from how the owner writes components, applied to everything** (chosen).

## Why this option

It is how the owner likes components to be structured, and they asked for ours to match: a preference, stated as such. It also carries out D57, which already said styled components and not inline classes; the code had drifted from it.

## Costs and consequences accepted

- A conversion of every component file, app and prototype, in stages, each proven to change no picture, while other work goes on in the same files.
- The components' interface changes: booleans become predicates (`disabled` becomes `isDisabled`), `Row` and `Column` lose their `$gap` and `$align` props in favor of `tiwi(Row)` with classes, files holding several components are split and renamed. Every caller changes with them.
- More lines per file: one utility a line, and a named element where a class string used to be.
- Four points are left open for the owner in the rules file: the accessible name's spelling, the `Text` component's variants, an enforced class order, and the one place where props are spread.

## Links

- `kit/docs/component-style.md`: the rules.
- [specs/13-app-framework.md](../specs/13-app-framework.md), section 7: styling.
- [D57](D057-styled-components-with-tailwind-classes.md), [D65](D065-tiwi-itself-with-a-patch-and-a-tiwi-macro-in-rust.md): the styling decisions it carries out.
- Tasks T148 (the code examples), T161 (the conversion).
