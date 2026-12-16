---
id: D57
title: Styling is written as styled components with Tailwind classes, in TypeScript and in Rust
status: decided
date: 2026-12-15
decided_by: owner
supersedes: []
superseded_by: []
refined_by: []
specs:
  - specs/02-desktop-environment.md
---

# D57: Styling is written as styled components with Tailwind classes, in TypeScript and in Rust

The framework's styling experience is a styled component declared once with its Tailwind classes and its variants, in the manner of the Tiwi library, and not Tailwind classes written inline on each element. The same experience is wanted in TypeScript and in Rust, with autocomplete and checking inside the class strings.

**Status:** decided on 2026-12-15 by the owner.

## Context

D41 asks for a developer experience close to React's. D52 accepts TSX, and accepts a Rust macro only if the editor's autocomplete and type checking work inside it. The first proof of our TypeScript layer (specs/02, section 10.22) compiled Tailwind classes written inline in `className` into style constants at build time. The Rust interface of the leading renderer is a chain of builder methods with no Tailwind vocabulary at all.

Tiwi (github.com/baqhub/tiwi, MIT) is a React library in which a component is declared with a tagged template: `tiwi.div` followed by a template string of Tailwind classes, with variants given as an object inside the template. Each variant becomes a typed, `$`-prefixed prop of the component; components can be extended; and where two active variants set the same property, the one declared later wins. The Tailwind editor extension completes class names inside the template once it is told the tag's name.

## Options considered

- **Inline Tailwind classes on each element** (`className="..."`), as in the first proof. Not the experience the owner wants.
- **Styled components with Tailwind classes and typed variants, as Tiwi does (chosen),** in TypeScript and in Rust.
- **The renderer's own builder methods in Rust,** with Tailwind in TypeScript only. This leaves the two languages with different styling vocabularies.

## Why

The owner's words: "the dev experience I want is not inline tailwind, it's something similar to Tiwi". And: "That's what I would like to support in both rust and JS, with rich autocomplete/typing inside the tailwind strings." It is a stated preference for a known way of working; no further reason was given. Tiwi's own description of its purpose is keeping structure and style separate, as styled-components does.

## Costs and accepted consequences

- The build-time Tailwind transform must understand the styled-component form: the base classes and every variant are compiled to style constants, and a small runtime merges them. Class strings are still never parsed when the app runs.
- Rust needs a macro of ours that reads the same class strings when the app is compiled, maps them onto the renderer, and generates typed variants. The Tailwind engine is JavaScript, so the Rust side needs its own resolver for the supported classes, kept in step with the TypeScript one by shared tests.
- Autocomplete inside the strings depends on the Tailwind language server in the developer's editor, for both languages. It knows all of Tailwind, not the subset a renderer can draw, so unsupported classes must be reported by our own tooling.
- Not settled by this decision: the exact Rust syntax, whether Tiwi itself gains an entry point for our framework or we ship a compatible library, and how far checking can go while typing as opposed to at build time. A proof is the next step.

## Supersedes and superseded by

Refines D41 and D52.

## Where the detail lives

- [specs/02-desktop-environment.md](../specs/02-desktop-environment.md), sections 10.12 and 10.22
- [specs/open-questions.md](../specs/open-questions.md), Q76
