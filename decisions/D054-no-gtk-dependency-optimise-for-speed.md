---
id: D54
title: The framework does not depend on GTK and is optimised for speed
status: decided
date: 2026-12-14
decided_by: owner
supersedes: []
superseded_by: []
refined_by: []
specs:
  - specs/02-desktop-environment.md
---

# D54: The framework does not depend on GTK and is optimised for speed

The UI framework we adopt does not take a dependency on GTK. Its rendering on our platform is chosen for speed and performance. If Native Shell is used, it is used with a backend other than its GTK one.

**Status:** decided on 2026-12-14 by the owner.

## Context

Four of the proofs run on 2026-12-14 ended in GTK 4: GTK from Rust, React on GTK, Day, and Native Shell, whose Linux backend draws inside GTK and uses GTK widgets for text. GTK brought mature text, input methods and accessibility at once. It also brought its own renderer choices, about 115 shared libraries per app, a look and a set of conventions owned by another project, and behaviour we would not control. The owner stated the position after the Native Shell result.

## Options considered

- **Build on GTK 4,** directly or through a framework that uses it. Most complete today, least work.
- **Adopt a framework and accept its GTK backend** as an implementation detail.
- **No GTK dependency; a renderer chosen for performance (chosen).**

## Why

The owner's words: "If we're using Native Shell, I'd rather use a different backend. If we're using a whole new framework, I'd rather not take a dependency on GTK. And optimize instead for pure speed/performance." The reasoning given is that a new framework should not inherit a large existing toolkit, and that speed is what to optimise for. No further reason was given.

## Costs and accepted consequences

- GTK 4 from Rust, React on GTK 4 and Day are out as the framework. Native Shell remains only with a different Linux backend, which today means its GPUI backend, found unfit in the proof, or one we write.
- What GTK gave for free on Linux has to come from the framework or from us: text shaping and editing, input methods, the accessibility tree, virtualised lists.
- Performance must be measured on real GPUs, which no proof has done yet (Q66), since the choice now rests on it.
- This is about the framework for our shell and apps. Third-party GTK apps from Flathub still run, with their own runtime.

## Supersedes and superseded by

Supersedes nothing. Narrows the choice in Q4. Reinforces D48 (native, state-of-the-art performance).

## Where the detail lives

- [specs/02-desktop-environment.md](../specs/02-desktop-environment.md), sections 10.12 to 10.17
- [specs/open-questions.md](../specs/open-questions.md), Q4
