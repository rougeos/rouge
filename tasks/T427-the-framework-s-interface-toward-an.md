---
id: T427
title: The framework's interface toward an installed app: numbered, checked at start, and tested against an older bundle
status: in-progress
owner: t656-app-package
area: kit
created: 2026-12-22
updated: 2026-12-23T18:53Z
---

## Goal

An app built against one build of the framework keeps working with a later build of the shared framework, or is refused with a plain message: today neither is true.

Asked by the app delivery proposal (T245): installed apps share one framework (D203), delivered as one extension whose branch is named by the framework's interface major, so that a breaking change is a new branch and old apps keep the old one. That is a promise about the interface between an app's bundle and the framework's native part.

What stands today:
- an app's bundle holds React, the renderer for React and the components; the shared part holds Node, the native module, the launcher and the fonts. Between them is the protocol of kit/docs/protocol.md and the native module's functions;
- nothing carries a version: the image's own build requires the bundle and the module to be built from the same commit, and checks it at build time, not at start;
- nothing tests an older bundle against a newer module.

So until this is done, every framework release is its own branch and every app is rebuilt with it, which first-party apps released together can live with.

## Done when

- [ ] The interface between a bundle and the shared part is written down as one list (the protocol's operations and events, the native functions, the launcher's arguments and environment, the fonts' names), with what counts as a compatible change.
- [ ] Both sides carry the interface's number; a bundle started against a shared part that cannot serve it ends with one line saying which is too old, never a blank window or a crash later.
- [ ] A check in the workflow starts a bundle built at an earlier tagged commit against today's module and runs a small behaviour suite; it fails when a change breaks the older bundle without raising the number.
- [ ] Checked by the coordinator and on main.

## Log

- 2026-12-22T04:58Z assigned: unassigned
- 2026-12-23T06:55Z The base system's coordinator makes this a condition of the first published app (2026-12-23, T656): until an app names the framework by its interface number, every change of the framework needs every app rebuilt, which is not the one shared copy the owner chose.
- 2026-12-23T18:43Z assigned: t656-app-package
- 2026-12-23T18:43Z started
- 2026-12-23T18:47Z The proposal is written and pushed: kit/docs/proposals/interface-number.md (19888cb73, kit/t427-interface-number).
  - It lists the interface, gives the rule of what is compatible, and says how a change fails by itself.
  - Read from the code, nothing built or run but a count: in seven days 109 landings touched six of the interface's files, 10 took at least one name away.
  - Waiting for the coordinator's answer before any code.
- 2026-12-23T18:53Z The coordinator agrees to number and step, worked out by the tool. Order: the props listed through serde are tried first on a hosted job; then the list, its check and the bundle's first line; then the older bundle's run.
  - New branch kit/t427-interface from kit/base-d2 (cb51f8ab5).
  - Asked the base system's and the Flatpak coordinators whether an app's update brings the framework's step with it, and how long an old number is kept.
