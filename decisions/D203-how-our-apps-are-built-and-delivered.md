---
id: D203
title: How our own apps are built and delivered; installed apps share one framework Flatpak, and the desktop, Settings and Files ship in the OS image
status: decided
date: 2026-12-21
decided_by: owner on the orchestrator's proposal
supersedes: []
superseded_by: []
refined_by: [D191]
refines: [D21, D73]
specs:
  - specs/10-reactive-data.md
  - specs/13-app-framework.md
  - specs/03-app-model.md
  - specs/17-first-party-apps.md
  - kit/docs/proposals/app-skeleton.md
---

# D203: How our own apps are built and delivered

Our own apps live in this repository, in a top-level `apps` folder. Apps installed from the store
share one copy of the app framework, which we deliver and sign as a Flatpak that apps depend on.
The desktop's own pieces, Settings and Files ship in the OS image, not as Flatpaks. They can start in TSX with Node in the image. The owner named Files and the store as candidates for a later Rust rewrite. How the app store is delivered remains open.

**Status:** decided on 2026-12-21 by the owner, on a proposal by the desktop's coordinator that
the base system's coordinator had read and agreed with. The answer came in two parts the same day
on task T244: the first answered three of four questions; the second answered the two points of
the third that were asked back (Files, and the order for Rust), and left the store open. Nothing
of it is built.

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

Two points of the third answer were asked back: whether Files and the app store ship in the image
too, and in what order the image's pieces are written in pure Rust (keep designing in TSX with
Node in the image and rewrite later; the Rust interface first; or no pure Rust). The owner, the
same day, second answer on T244:

> 1. Files yes. Store I'm not sure. We will be bundling some flatpaks in the image anyway. I'm
> just unsure about tying store updates to OS updates. Could we make some flatpaks non removable
> maybe? (Just hidable in the UI, like on iOS), so that users can't get stuck. 2. I think we'll
> move the core components to Rust anyway, so that shouldn't be a problem. And Node will end up in
> the image as the flatpak shared layer, but if we can avoid having 2 copies of it it's probably
> for the better. But yes, let's keep things TSX for now, with Node in the image. We'll move
> things to Rust later when we've built confidence.

### Clarification for the apps coordinator

The owner confirmed the source layout and distribution on 2026-12-21 (T118).

> Each app will be a folder in apps/
>
> Most apps will be shipped as their own flatpak, in our own registry, signed.

The individual apps and the shared framework are separate packages. The registry format, signing process and trust setup remain open in T245.

The owner also clarified the language choice for apps (2026-12-21, T392).

> Apps can be JS for now if it helps with quick iteration time, but the core apps, mainly files and store, might end up being rewritten in rust at some point so that we don't have to ship node outside of flatpak.

This explains the aim behind a possible rewrite. It sets no date and leaves the store's packaging open. The [data model](../specs/10-reactive-data.md) describes how to preserve existing user data across a change of language.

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
- **One copy of Node, the owner's aim:** "if we can avoid having 2 copies of it it's probably for
  the better". Until the image's own pieces are written in Rust there are two copies: one in the
  image, for those pieces, and one in the framework Flatpak. There is one when the image's pieces
  are Rust. The owner also said "Node will end up in the image as the flatpak shared layer"; with
  the later correction below, the framework Flatpak is installed after the OS and is not inside
  the image. How the two sentences fit is not settled.
- **3.** "OS + Settings + DE" is read as: the desktop's own pieces (the background, the menu bar,
  the dock, notifications, the launcher) and Settings ship in the OS image. "Shipped with the
  desktop" is read as shipped with the OS, which carries the desktop; that is the coordinator's
  reading, stated to the owner in the question asked back on T244. **Files** ships in the image
  too ("Files yes").
- **Rust, and when (original direction on T244, qualified above for apps in T392).** The first answer named pure Rust for what the image ships, so that Node is
  not needed outside the Flatpak's dependencies. The second set the order: what ships in the image
  is written in TSX for now, with Node in the image, and moves to Rust later ("We'll move things
  to Rust later when we've built confidence"). No work on the Rust interface is started for this
  now. It agrees with D66 (the shell in Rust eventually, prototyped in TypeScript).
- **An expectation, not a decision:** "I think we'll move the core components to Rust anyway". No
  date and no order are attached to it.
- **Flatpaks that come with the OS.** The second answer said "We will be bundling some flatpaks in
  the image anyway." The owner then corrected the base system's coordinator's reading of it:
  "For flatpaks: I don't think we should ship them as part of OS updates. What I meant is more that some could ship with the base installer. (So that they can be installed as a post-install step)" (the owner, 2026-12-21, as relayed by the base system's coordinator). So some Flatpaks ship with the installer and are installed as a step after
  the OS is installed. They are not inside the image and not part of OS updates. This is a fact
  from the owner for the base system, not a design.

  **Refined by [D191](D191-core-apps-start-in-the-image-as-flatpaks.md) the same day.** Answering
  the base system's question, the owner changed the direction: "Maybe we start as part of the
  image at first, on launch it picks the most recent (either from the flatpak store, or from the
  update)". So the core apps are Flatpaks inside the image (a read-only installation), an app may
  also be updated on its own into the account, and the newer copy runs. The sentence above, "not
  inside the image and not part of OS updates", no longer holds for the core apps; D191 holds the
  owner's words whole, and the two trials the base system runs before anything is built.

## Not decided

- **The app store** (Q212). The owner is not sure. Their doubt, in their words: "I'm just unsure
  about tying store updates to OS updates." Their idea, also theirs: "Could we make some flatpaks
  non removable maybe? (Just hidable in the UI, like on iOS), so that users can't get stuck." Read
  with the correction above, the question is: is the store one of the Flatpaks shipped with the
  installer, updating on its own, and how is a person kept from being stuck without it (made
  non-removable, or always installable again from a copy on the disk)? It waits on the base
  system's coordinator. Its answer so far, an expectation and not a result (its task T288, not
  yet run): such Flatpaks are carried by the installer beside the image and installed after the
  OS; from then on they are ordinary installed apps, updated by Flatpak and untouched by an OS
  update or a rollback. "Not removable, only hidable" then does not come for free: nothing makes
  an installed app unremovable by its owner's own programs, so it needs its own answer, to be
  proposed (the cheap one that still keeps a person from being stuck: a copy kept on the disk to
  install again from). Where these Flatpaks are installed is open: apps are per account (D34), and
  no account exists when the installer runs.
- **How one copy of Node is reached** (the owner's aim above): not designed; two copies until the
  image's pieces are Rust.
- **When the image's pieces and the core components move to Rust:** later, not placed.
- **The framework Flatpak's form**, name, remote and signing (T245).
- **The namespace of our apps' ids** (T242).

## Why

The owner's own reasons are only those in the words above: TSX for now and Rust "later when
we've built confidence"; one copy of Node rather than two, as "probably for the better"; and, for
the store, the doubt about tying its updates to OS updates. The reasons below are the proposal's:
the desktop coordinator's recommendation, which the base system's coordinator agreed with. They are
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
- **Settings and Files in the image** (the proposal's reason for the system apps): they are part
  of the OS, always there, not removable, and built and updated with it; Files also keeps a folder
  cache with no window open (D91) and shows all of the user folder.

## Costs and consequences accepted

- We carry a framework Flatpak, its remote and its signing, as the store needs anyway.
- A fix to the desktop, to Settings or to Files reaches users only with an OS release.
- The image carries Node and the framework's JavaScript side until its pieces move to Rust.
- Settings and Files are not sandboxed. The base system's coordinator agreed to that under three conditions,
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
Answers Q213; narrows Q212 to the store.
[D191](D191-core-apps-start-in-the-image-as-flatpaks.md) replaces the earlier installer-only plan for core Flatpaks. It keeps the separate treatment of Files, Settings and the desktop, and leaves the store conditional on the permissions trial.

## Where the detail lives

- `kit/docs/proposals/app-skeleton.md`: the proposal, its options, measurements and the
  questions as they were put.
- [Spec 13](../specs/13-app-framework.md), section 1; [spec 03](../specs/03-app-model.md),
  section 1; [spec 17](../specs/17-first-party-apps.md).
- Tasks T244 (the proposal and the skeleton), T245 (the framework Flatpak, the base system's).
