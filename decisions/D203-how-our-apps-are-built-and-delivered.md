---
id: D203
title: How our own apps are built and delivered; installed apps share one framework Flatpak, and the desktop and Settings ship in the OS image
status: decided
date: 2026-12-21
decided_by: owner on the orchestrator's proposal
supersedes: []
superseded_by: []
refined_by: []
refines: [D21, D73]
specs:
  - specs/13-app-framework.md
  - specs/03-app-model.md
  - specs/17-first-party-apps.md
  - kit/docs/proposals/app-skeleton.md
---

# D203: How our own apps are built and delivered

Our own apps live in this repository, in a top-level `apps` folder. Apps installed from the store
share one copy of the app framework, which we deliver and sign as a Flatpak that apps depend on.
The desktop's own pieces and Settings ship in the OS image, not as Flatpaks, and what ships in the
image is meant to be written in pure Rust, so that Node is needed only as a dependency of the
framework Flatpak.

**Status:** decided on 2026-12-21 by the owner, answering three of four questions on task T244,
on a proposal by the desktop's coordinator that the base system's coordinator had read and agreed
with. Nothing of it is built. Two points of the third answer are not decided (below).

## Context

Our first-party apps (D92: Files, Settings, a browser, Mail and Calendar, Messages, Photos, Notes,
a video player, a passwords manager, the app store) will be written on our app framework by a
coordinator of their own. Until now the framework's apps lived inside the framework's folder,
were started by scripts written for each one, and nothing said how an app is packaged for our OS:
spec 13 listed "packaging an app (a Node app as a Flatpak, spec 03)" as not designed.

An app on the framework is, at run time, Node, the framework's native module (the core and the
renderer), a launcher, the framework's fonts, and the app's own bundle of JavaScript. Measured on
2026-12-19 (`kit/docs/proposals/app-skeleton.md`, sections 0 and 8): the framework's part is about
195 MB on disk (about 160 MB with Node stripped) and 40 to 68 MB to download per architecture; the
task board app's bundle is a third of a megabyte.

Every app the user installs is a Flatpak (D21), in one Flatpak installation per user (D34), with
its data in `~/apps/<id>/data` by our Flatpak patch (D108). The desktop shell is written in Rust
eventually and may be prototyped in TypeScript (D66).

## Options considered

From the proposal, section 4:

1. **Where our apps live:** this repository, in a top-level `apps` folder; or a repository per app.
2. **How installed apps get the framework:** (a) one shared copy, delivered and signed by us, that
   apps depend on (as a whole Flatpak runtime of ours, or as a Flatpak extension over the stock
   Freedesktop platform); (a′) a shared base copied into each app at build time; (b) the
   framework bundled inside every app; (c) apps use the OS image's copy of the framework, exposed
   into their sandbox.
3. **Which of our apps are part of the OS:** (d) shipped in the image, not as Flatpaks, for the
   desktop's pieces, Files, Settings and the app store (the recommendation); or the desktop's
   pieces only; or all of our apps.

## The decision, in the owner's words

Owner, 2026-12-21, answering T244:

> 1. Yes. 2. Yes, we can have a core framework flatpak that apps depend on and share. 3. I think
> it makes sense for OS + Settings + DE to be shipped with the desktop. We can also make these in
> pure Rust so that we don't need a copy of Node outside of flatpak deps.

The fourth answer, about permission reasons, is recorded in
[D204](D204-an-app-may-give-a-reason-for-each-permission.md).

## How it is read

- **1.** Our apps live in this repository, in a top-level `apps` folder beside `kit/`, the
  apps' coordinator's part. How its packages share the framework's npm workspace is the
  coordinators' to settle (the proposal recommends one workspace and one lock file at the
  repository's root).
- **2.** Installed apps, our own included, depend on one framework Flatpak that we build, deliver
  and sign. Its form (a whole runtime from our freedesktop-sdk pin, or an extension over the stock
  Freedesktop platform), its name, the remote it comes from and how it is signed are not decided:
  the base system's coordinator proposes them with numbers (task T245). Its Node is the same
  element as the image's (T231), built once, for as long as the image carries Node.
- **3.** "OS + Settings + DE" is read as: the desktop's own pieces (the background, the menu bar,
  the dock, notifications, the launcher) and Settings ship in the OS image. "Shipped with the
  desktop" is read as shipped with the OS, which carries the desktop; that is the coordinator's
  reading, stated to the owner in the question asked back on T244. The second sentence states the
  direction that what the image ships is written in pure Rust, so that the image needs no Node
  and Node exists only as a dependency of the framework Flatpak. It agrees with D66.

## Not decided

- **Files and the app store.** The proposal put both in the image; the owner named neither.
  Asked back on T244 (Q212).
- **The order for pure Rust.** The Rust interface for writing apps is not built (its style macro
  exists; the component library is TSX). Whether the image's pieces keep being designed in TSX
  meanwhile, with Node in the test image until the last is rewritten, or whether the Rust
  interface comes first, is asked back on T244 (Q213).
- **The framework Flatpak's form**, name, remote and signing (T245).
- **The namespace of our apps' ids** (T242).

## Why

The owner gave no reason beyond the words above. The reasons below are the proposal's: the
desktop coordinator's recommendation, which the base system's coordinator agreed with. They are
not the owner's statements.

- **This repository:** the framework changes every day and publishes nothing; an app beside it
  changes with it in one commit and one run, where an app in its own repository would need a
  framework release for every change it depends on.
- **One shared framework:** ten apps would hold about 200 MB of framework instead of up to 2 GB,
  download about 45 to 70 MB once instead of each time, take a fix to Node or the renderer
  without each being rebuilt, and share the framework's code in memory (the last two points are
  expected, not measured). Using the image's copy instead was not recommended: Flatpak reserves
  `/usr` and reaches the host's files there only by exposing the whole of it to the app
  (read in Flatpak's source), and an app would then break with an OS update or wait for one.
- **The desktop's pieces in the image:** they are bound to the compositor and the session
  contract they were tested with, and an OS update is atomic and can be rolled back, which an
  update of the desktop alone could not be (the base system's coordinator's reason). They also
  cannot be ordinary Flatpaks: they draw on connections the compositor hands them.
- **Settings in the image** (the proposal's reason for the system apps): it is part of the OS,
  always there, not removable, and built and updated with it.

## Costs and consequences accepted

- We carry a framework Flatpak, its remote and its signing, as the store needs anyway.
- A fix to the desktop or to Settings reaches users only with an OS release.
- Settings is not sandboxed. The base system's coordinator agreed to that under three conditions,
  which apply to every system app shipped unsandboxed: it runs as the user with no privilege of
  its own, and anything privileged goes through a service that checks its caller; nothing that
  parses content the user did not write runs inside it (a sandboxed helper does); and the unit
  protections that cost nothing are on by default.
- D21 is read as covering what the user installs; apps that ship in the image are not installed,
  and spec 03 says so.
- Until the framework Flatpak exists, apps run unsandboxed from the image's copy of the framework
  in the development image, so that app work does not wait for packaging.

## Supersedes and superseded by

Refines D21 (which of our apps are Flatpaks) and D73 (one repository: our apps are in it too).
Supersedes nothing.

## Where the detail lives

- `kit/docs/proposals/app-skeleton.md`: the proposal, its options, measurements and the
  questions as they were put.
- [Spec 13](../specs/13-app-framework.md), section 1; [spec 03](../specs/03-app-model.md),
  section 1; [spec 17](../specs/17-first-party-apps.md).
- Tasks T244 (the proposal and the skeleton), T245 (the framework Flatpak, the base system's).
