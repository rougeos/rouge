---
id: D179
title: A published JavaScript package may be a build input when it is text, pinned by hash, and holds no machine code
status: decided
date: 2026-12-19
decided_by: orchestrator
supersedes: []
superseded_by: []
refined_by: []
specs: [7, 13]
---

# D179: A published JavaScript package may be a build input when it is text, pinned by hash, and holds no machine code

A package published on the npm registry by its own project may be a source of one of our elements, on three conditions: it is pinned by the hash in our lock file, it holds JavaScript text and nothing compiled for a machine (no native module, no executable, no WebAssembly), and its licence is recorded like any other source's. Anything in such a package that is machine code is built from its own source instead.

## Status

Decided on 2026-12-19 by the base system's coordinator, as a reading of the from-source rule (D18) for a case it did not cover. It was not put to the project owner first; the owner can overturn it.

## Context

The base is built from source and every build input is pinned (D18). The desktop's apps can be written in TypeScript on React (D43, D44), and an app is delivered as one JavaScript file, a bundle, that holds the app, our framework's packages, and React with its reconciler and scheduler. To put the framework on the image as elements (the desktop's proposal, `kit/docs/proposals/framework-on-the-image.md`), that bundle has to be made inside the build sandbox, which has no network. Making it needs a handful of packages from the npm registry: React and its two companions, which end up inside every bundle, and three that are used only while building (a style engine, and two small helpers for source maps).

A published npm package is not the project's repository. It is what the project's own build produced: JavaScript, often transpiled from TypeScript and sometimes bundled. So the question was whether such a package counts as a source.

The same week, a prebuilt Node binary inside an element was refused and Node was built from its source (T231). The proposal's own option of taking finished bundles from our CI as files was set aside in the proposal for the same reason.

## Options considered

1. **Published packages as sources, under conditions** (chosen).
2. **Build each package from its repository.** React, the style engine and the helpers are each built with tools that are themselves npm packages, by the hundred. Building them from their repositories would bring in far more published packages than it removes.
3. **Bundles made outside the image build, taken in as files pinned by hash.** An input built by us outside the build: the class of thing that was refused for Node.

## Why

- The line that was drawn for Node is about machine code that cannot be read or rebuilt: a binary for one architecture. A published package of JavaScript text is the same on every architecture, can be read, and is pinned by a hash that the project's own lock file already records.
- freedesktop-sdk's own sources are in the same position: a release tarball holds generated files (configure scripts, pre-generated parsers), and Node's source release, which we build, carries JavaScript that its project bundled beforehand. Asking more of six small packages than of the base under them would be a rule we do not keep anywhere else.
- Option 2 does not reach its goal: the tools that would build these packages come from the same registry.
- The parts that are machine code are kept on the other side of the line: the bundler (a Go program) and the parser our style compiler uses (a Rust library) are published on the registry as binaries, and both are built from their source instead.

## Costs and accepted consequences

- JavaScript from the registry is on the image: React, its reconciler and its scheduler are inside each app's bundle. That is how every app written on React is made; here they are at least pinned and the same on every build.
- We trust the registry's copy of a package to be what its project built. The hash protects against a change after we pinned it, not against a bad publication. This is the same trust placed in any release tarball.
- A check has to enforce the conditions, or they will erode: the element that takes these packages fails when one of them holds a native module, an executable or a WebAssembly file, and fails when its list disagrees with the lock file.
- The list is short today (six packages, and the JavaScript wrappers of the two tools built from source). If it grows into dozens, the rule still holds, but the way the list is kept (generated from the lock file) has to keep up.

## Supersedes and superseded by

Refines D18 for this case. Supersedes nothing.

## Where the detail lives

- [specs/07-from-source-base.md](../specs/07-from-source-base.md), section 12.
- `kit/docs/proposals/framework-on-the-image.md`, section 2 (the desktop's proposal and its options).
