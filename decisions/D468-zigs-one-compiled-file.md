---
id: D468
title: Our build may start from the one compiled file in Zig's own source package
status: decided
date: 2026-12-28
decided_by: lead-coordinator
supersedes: []
superseded_by: []
refined_by: []
refines: [D18, D179]
specs:
  - specs/07-from-source-base.md
  - specs/37-containers.md
---

# D468: Zig's one compiled file

The compiler of the language Zig may be built from Zig's official source package as it comes, with the one compiled file that is in it. The file is pinned by its hash and used only while building. Nothing of it is on an image.

**Status:** decided on 2026-12-28 by the lead coordinator, who has the owner's authority, on the recommendation of the base system's coordinator (task T826). Tried on a build machine; not built into the image yet.

## Context

Everything on the image is built from source (D18), and D179 counts WebAssembly as compiled code. The Terminal is to show the sessions of every dev environment, and they go on when its window is closed (D432). The two programs chosen for that are written in Zig: zmx, which keeps the sessions, and libghostty, the candidate for the Terminal's engine (D152, D502). freedesktop-sdk, our base, has no Zig.

Zig's compiler is written in Zig, so its build has to begin with something. Zig's source package brings a small version of the compiler for that, already compiled: `stage1/zig1.wasm`, 3.2 MB. The build turns it into C, compiles that, and builds the real compiler from source with the result.

## The options

1. **Allow this one file, by name** (chosen).
2. **No exception.** The session keeper and the Terminal would be made on a Rust library, `alacritty_terminal`. A person would see no pictures inside the terminal and no blinking text, and the part that puts a screen back after a window was closed would be ours to write.
3. **No exception, and the compiler's whole history built step by step** from its last version in C++, of 2022: about a hundred builds and eight versions of LLVM to keep up, for a tool that is not on the image.

## Why

- Every compiler that is written in its own language has such a first step. The base under us takes one already: freedesktop-sdk starts Rust from the ready-made compiler of the release before, pinned by hash, and that is much larger.
- Fedora made the same exception for the same file in 2023.
- The file comes with the official source package, and only the compiler's first stage is made of it.

## Costs and consequences accepted

- We trust Zig's makers to have compiled the file from their own source. A third party has checked that for version 0.13, by making the same file again; no such check is known for the version we would use.
- The exception is for this file alone. Another compiled file in a source is asked about again.
- It is looked at again when freedesktop-sdk has Zig, or when somebody publishes a checked way to make the file for the version that we use.
- Since 2026-12-29 the sessions are kept by a small program of our own in Rust, which did better than zmx in the same trial (T2354). What still wants Zig is libghostty, if the Terminal takes it.
- Zig can be built in two ways, and which one is taken is still open. Without a second LLVM it takes about ten minutes and needs small patches of ours at each version of Zig. With an LLVM of our own it takes just under two hours and needs none. Both were tried on x86_64 on 2026-12-28; zmx from either kept a shell over a closed window.

## Links

- [D18](D018-from-source-base.md) and [D179](D179-published-javascript-packages-as-sources.md): what counts as a source
- [D432](D432-a-person-links-an-app-and-a-server-in-each-environment.md): what it is for
- Tasks T826 and T2354
