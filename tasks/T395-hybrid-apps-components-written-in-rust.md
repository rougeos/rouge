---
id: T395
title: Hybrid apps: components written in Rust, used fully typed from TypeScript (study and proposal)
status: in-progress
owner: hybrid apps study agent
area: kit
created: 2026-12-22
updated: 2026-12-22T03:44Z
---

## Goal

The owner, 2026-12-21:

"As part of the tooling, we might want to explore how we'll allow people to build hybrid apps: how an app could write some components in Rust and then easily consume them fully typed on the TS side."

What stands already: the framework's spec says an app often starts in React and more of it moves to Rust over time, and that a hybrid app sharing components between the two should be possible (D58). The Rust interface is a design, React-like (D64), with no app built on it yet. The apps' side has heard from the owner that the core apps, mainly Files and the store, might be rewritten in Rust at some point.

This task is a study and a proposal, with nothing landed in the framework:
- how a component written in Rust inside an app is declared, built and loaded beside the app's TSX;
- how its props, events and children reach TypeScript fully typed (types generated from the Rust declaration, and what a developer runs or does not have to run);
- what crosses between the two at run time (the tree, state, handlers, context, text, styling with Tiwi on both sides), and what it costs;
- how it is developed (hot reload on each side), checked and shipped (one app, one bundle, one native part per architecture);
- what other frameworks do for the same problem, and what to take from each.

It ends in options with their costs, a recommendation, and the questions that are the owner's.

## Done when

- [ ] A proposal in kit/docs/proposals/, read by the coordinator: the options, each with what a developer writes on both sides, how the types are produced, what it costs at build and at run time, and what it asks of the framework.
- [ ] A small worked example written out on both sides (the Rust component and the TSX that uses it), and, if cheap, a throwaway prototype of the type generation.
- [ ] The owner's choices put to the owner through the inbox, with a recommendation.

## Log

- 2026-12-22T03:33Z started
- 2026-12-22T03:37Z Read the framework's spec and docs, and the code at the line between React and the core.
  - Spec 13 section 6 already proposes the shape: Rust components compiled into the app's native module, registered by name, a typed React component generated for each, run in the core on the interface thread. Nothing of it is built.
  - The Rust interface itself is not started (crates/kit holds a README only). tiwi! is the one piece that exists.
  - Node ids are chosen by the client (React counts from 1 on its thread), so a second writer of the tree needs ids of its own.
  - Every event goes through one sink to the JavaScript thread. Template list events are already translated in the backend before they leave, which is where Rust-owned events could be taken off.
  - Element kinds implemented natively (scene, template list) are typed by hand in packages/react/src/elements.ts and wrapped by a hand-written component.
- 2026-12-22T03:44Z Prior art read from official documentation (generic searches only).
  - The closest precedents to taking types from the compiled Rust: napi-rs (its macro writes type data while compiling, its build command collects it into index.d.ts) and UniFFI's library mode (the description is embedded in the built library and read from the file).
  - React Native's codegen goes the other way: the spec is written in TypeScript and the C++ is generated from it.
  - A throwaway prototype of type generation from the compiled declaration is written (outside the repository's tracked files) and queued on the remote machine; nothing of the run-time bridge is built.
