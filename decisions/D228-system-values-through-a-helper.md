---
id: D228
title: A TSX app reads system values from typed sources, fed by a helper process of ours
status: decided
date: 2026-12-22
decided_by: kit coordinator
supersedes: []
superseded_by: []
refined_by: [D237]
refines: [D209, D224]
specs:
  - kit/docs/proposals/system-values.md
  - specs/13-app-framework.md
---

# D228: System values through a helper

An app written in TSX reads and sets a system value (the battery, the volume, a player, the brightness) through a typed source of the framework's, in a controller hook of its own. Underneath, the value is read by a small helper process of ours, one per family of values, which the framework starts at the first watch and reads as lines of JSON.

**Status:** decided on 2026-12-22 by the kit coordinator, on the study of task T556. The owner had put one of the three ways out of reach for now (D224); the choice between the other two was the coordinator's to make, and the owner may change it.

## Context

The menu bar and Settings need values that no TSX code could read: the volume lives in the sound server, which has no D-Bus interface; the players and the power service are on D-Bus; the brightness is in the kernel's files and in the login service. The framework had no binding for any of them. The bar read its battery from the kernel's files in TypeScript.

D224 says an app is all TSX or all Rust for now. So "the app writes that part in Rust" is not an answer available today.

The study is `kit/docs/proposals/system-values.md`. It built two throwaway prototypes of one read (the power service's battery level, with its change signal) and measured them on aarch64, in a plain Node process, against a stand-in service on a private bus.

## Options considered

1. **A module of the framework's in the app's process.** A second native module, loaded only by an app that watches a value.
2. **A helper process of ours.** Started by the framework's package at the first watch of a family, read as lines of JSON on a pipe, as the compositor's feed to the bar already is.
3. **The app's own Rust for data, loaded by the framework.** This is part of what D224 deferred, so it was costed and not built.

What an app's author writes is the same for the first two: `useSystemValue(power.displayDevice)` and `useSystemWrite(sound.defaultOutput)` inside a controller hook, faked on the canvas like any controller (D209). No bus name, object path, process or protocol shows.

## The decision

The second: a helper, behind that interface.

- One typed source per value, in a package of the framework's. The list grows by need; it is not a general D-Bus binding.
- One helper per family of values (power first, then sound), started at the first watch and ended after the last.
- The helper is ours, in a Cargo workspace of its own, so that its dependencies never enter the renderer's build or the compositor's.
- Its D-Bus library runs on a Tokio runtime.
- A write is a request: the value shown is the one read back from the service, and a refusal comes back in the service's words. The framework adds no permission of its own.
- Added on 2026-12-23 by the coordinator (task T660): a value that is only files may be read in the app's own process, with no helper. An author writes the same against it. The first is the account's standard folders (`folders.standard`): one small text file and a look at each folder it names, with no service and no library that could fail in the app.

## Why

- **A fault stays in the helper.** The sound server's library is C, with a loop and threads of its own. In the app's process a fault there ends the app, and the bar is a piece of the shell. In a helper it ends the helper, which is started again.
- **Measured, it costs about the same as the module.** First value 3 to 15 ms after the start; a change reaches the app in 0.3 to 5.6 ms; no thread added to the app; the helper itself about 2.5 MB of private memory.
- **Nothing at rest.** 0 wakeups in 10 seconds in the app and in the helper. This holds only on Tokio: on the D-Bus library's default executor one idle pool thread woke twice a second for ever, which is why Tokio is part of the decision.
- **An app that asks for nothing pays nothing measurable:** no module mapped, no child, no thread, no wakeup.
- **The author's code does not name the way.** So the way underneath can change later, for one family or for all, without an app's line changing. This is the coordinator's reading of the design; it was not tried.
- **The third way gives nothing here that the first two do not.** The values are few and the same for every app, so the framework is the place to write each read once. D224 is therefore not touched.

## What it costs, and what is accepted

- **A process per app per family.** The bar and Settings both watching the battery run two helpers. A session service shared by all apps would save that; it would be a new service that any local process can reach, and it is not needed yet.
- **New dependencies for good:** the D-Bus library and Tokio, 77 crates in the prototype, neither in the framework's lock before. Every licence seen is MIT, Apache-2.0, ISC or Unicode-3.0, or a choice that includes one of the first two; the list is made crate by crate before they are added, and anything else comes back to the coordinator (D122).
- **A line protocol** between the package and its helpers, versioned with the framework.
- **A value read at a high rate** (the bar's spectrum, 20 readings a second) may be better served in the app's process. Its cost over a pipe was not measured; it is decided at that step.
- **A sandboxed app** reaches only what its sandbox gives, whichever way is chosen: no system bus. A portal or a broker of ours would be needed, and nothing asked today needs one. That ceiling is the base system's to set.
- **Not measured by the study:** a real app with a window, x86_64, a real system bus and battery, and any write. The first build measures them (T570).

## Links

- `kit/docs/proposals/system-values.md` (the study, with its numbers and what each is: read, measured, or conjecture).
- Tasks T556 (the study) and T570 (the build). Decisions D209, D224, D122.
