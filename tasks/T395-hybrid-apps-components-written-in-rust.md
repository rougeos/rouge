---
id: T395
title: Hybrid apps: components written in Rust, used fully typed from TypeScript (study and proposal)
status: done
owner: hybrid apps study agent
area: kit
created: 2026-12-22
updated: 2026-12-22T13:28Z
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

## Choice

Hybrid apps: where should a component written in Rust run when the screen around it is TSX?

The proposal is kit/docs/proposals/hybrid-components.md, with a worked example on both sides. What a developer writes is the same in every option: a Rust file with a props struct, imported from TSX by its file name, its props checked by TypeScript. A prototype generated the types from the compiled Rust and TypeScript caught nine wrong uses out of nine.

Unless you say otherwise, I take these with it:
- the types are generated from the compiled Rust, and the generated files are committed with a check that they are current;
- an app's Rust ships as one small library, loaded by the shared framework;
- at first a Rust component takes its data as props, and controllers stay in TSX;
- the shape is decided now and built when the Rust interface is started, as its first user (D203 put that later).

Nothing was measured at run time: no bridge is built, and the weeks are estimates.

1. On the app's thread, beside React. A Rust handler that calls a TSX handler shows both changes in one frame. No app code on the thread that draws. No change to the core. It is the runtime an app with no Node will use. Cost: a Rust drag waits while a TSX handler is busy, as TSX does (scrolling and motion do not). About 4 weeks after the Rust interface.
2. On the interface thread, in the core (what the spec proposes today). A Rust interaction never waits for JavaScript. Cost: a call from Rust to TSX lands a frame or more later, so one update can show in two steps; app code runs on the thread that draws, and a slow component stalls the window. About 5 to 6 weeks.
3. As WebAssembly on the app's thread. Like the first, with no native code in the app. Cost: no database or files from Rust, and it is not the path to an app without Node.

Lean: 1

## Answer

- 2026-12-22T13:27Z wrote: Let's not do this for now. We'll tackle hybrid apps later. We can support full Rust or full TSX for the time being, and find the correct shape for hybrid once we have more miles on the framework.

## Done when

- [x] A proposal in kit/docs/proposals/, read by the coordinator: the options, each with what a developer writes on both sides, how the types are produced, what it costs at build and at run time, and what it asks of the framework.
- [x] A small worked example written out on both sides (the Rust component and the TSX that uses it), and, if cheap, a throwaway prototype of the type generation.
- [x] The owner's choices put to the owner through the inbox, with a recommendation.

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
- 2026-12-22T03:51Z Proposal pushed: kit/docs/proposals/hybrid-components.md on kit/t395-hybrid-study (629182af, Markdown only), indexed in kit/docs/README.md.
  - Three places a Rust component could run: A on the interface thread in the core (spec 13 section 6 as written), B on the app's thread beside React sharing its batches, C as WebAssembly on the app's thread.
  - Recommendation (mine): B, with types generated from the compiled Rust and a small library per architecture loaded by the shared framework; decide the shape now, build it when the Rust interface starts.
  - Six questions for the owner are in its section 11.
- 2026-12-22T03:51Z Type-generation prototype ran on the remote machine (aarch64), not committed:
  - cold build 1.9 s; library 547 KB with stand-ins only; describe and write the declaration 0.8 ms; a one-line edit rebuilt and rewritten in 0.21 s.
  - Kit's tsc 7.0.2 resolved the .rs import through allowArbitraryExtensions, passed the right use and caught each of nine wrong ones in 0.20 s; loosening the declaration on purpose made the check fail.
  - No run-time bridge was built.
- 2026-12-22T03:51Z checked: A small worked example written out on both sides (the Rust component and the TSX that uses it), and, if cheap, a throwaway prototype of the type generation.
- 2026-12-22T03:52Z checked: A proposal in kit/docs/proposals/, read by the coordinator: the options, each with what a developer writes on both sides, how the types are produced, what it costs at build and at run time, and what it asks of the framework.
- 2026-12-22T03:52Z Proposal read by the coordinator and on main (0bdb2b11): kit/docs/proposals/hybrid-components.md.
  - The coordinator agrees with its recommendation: the Rust component runs on the app's thread beside React and writes into the same batch; its types are generated from the compiled Rust; its native part is a small library the shared framework loads.
  - The reason that weighs most, in the coordinator's reading: a hybrid app is made of calls across the line (a Rust row calling a TSX handler), and only this option shows both sides' changes in one frame, the rule the owner set for apps (D70, D76). It is also the same runtime an app with no Node will run, with another host.
  - What it gives up, to be said to the owner plainly: a Rust component's own updates wait while a TSX handler is busy, as TSX does; scrolling and declared motion do not.
  - It departs from spec 13 section 6 (proposed, Q77), which put the component on the interface thread; the spec changes only on the owner's answer.
  - Nothing measured at run time: no bridge was built. Every size of work is an estimate.
- 2026-12-22T03:52Z asked: Hybrid apps: where should a component written in Rust run when the screen around it is TSX? The proposal is kit/docs/proposals/hybrid-components.md, with a worked example on both sides. What a developer writes is the same in every option: a Rust file with a props struct, imported from TSX by its file name, its props checked by TypeScript. A prototype generated the types from the compiled Rust and TypeScript caught nine wrong uses out of nine. Unless you say otherwise, I take these with it: - the types are generated from the compiled Rust, and the generated files are committed with a check that they are current; - an app's Rust ships as one small library, loaded by the shared framework; - at first a Rust component takes its data as props, and controllers stay in TSX; - the shape is decided now and built when the Rust interface is started, as its first user (D203 put that later). Nothing was measured at run time: no bridge is built, and the weeks are estimates. (1: On the app's thread, beside React. A Rust handler that calls a TSX handler shows both changes in one frame. No app code on the thread that draws. No change to the core. It is the runtime an app with no Node will use. Cost: a Rust drag waits while a TSX handler is busy, as TSX does (scrolling and motion do not). About 4 weeks after the Rust interface.; 2: On the interface thread, in the core (what the spec proposes today). A Rust interaction never waits for JavaScript. Cost: a call from Rust to TSX lands a frame or more later, so one update can show in two steps; app code runs on the thread that draws, and a slow component stalls the window. About 5 to 6 weeks.; 3: As WebAssembly on the app's thread. Like the first, with no native code in the app. Cost: no database or files from Rust, and it is not the path to an app without Node.)
- 2026-12-22T13:27Z answered: Let's not do this for now. We'll tackle hybrid apps later. We can support full Rust or full TSX for the time being, and find the correct shape for hybrid once we have more miles on the framework.
- 2026-12-22T13:28Z checked: The owner's choices put to the owner through the inbox, with a recommendation.
- 2026-12-22T13:28Z done

## Result

Deferred by the owner, 2026-12-22: "Let's not do this for now. We'll tackle hybrid apps later. We can support full Rust or full TSX for the time being, and find the correct shape for hybrid once we have more miles on the framework."

Recorded as D224. An app is all TSX or all Rust for now.

The study is on main as kit/docs/proposals/hybrid-components.md, with a status line saying none of its options is chosen. It is the starting point when the question is opened again (Q77 stays open, marked deferred).
