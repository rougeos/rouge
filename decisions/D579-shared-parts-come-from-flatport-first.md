---
id: D579
title: The parts that apps share come from Flatport first, and from Flathub when Flatport has not got them
status: decided
date: 2027-01-01
decided_by: owner
supersedes: []
superseded_by: []
refined_by: []
refines: [D459]
specs:
  - specs/03-app-model.md
---

# D579: Shared parts come from Flatport first

Most apps do not bring everything they need. They run on a runtime, a set of libraries that many apps share, and on parts that go with it, such as the one for the graphics card. When an app needs such a part and the computer does not have it, it is taken from Flatport. Flathub is asked for it when Flatport does not have it. This holds for every app, whichever source the app itself is from.

**Status:** decided on 2027-01-01 by the owner. Built, and in the development image since 2027-01-02 (task T3093).

## Context

A new computer knows three sources of apps, in one order: Rouge's own, Flatport and Flathub ([D459](D459-three-sources-of-apps-in-one-order.md)). That order counted for apps alone. Flatport had no runtimes when it began, so the system said of it that it gives apps and nothing else, and took every runtime from Flathub.

Flatport then began to offer runtimes of its own. The system went on refusing them. An app of Flatport that names one of these parts itself, as Blender did, could not be installed.

## What the owner decided

The coordinator had planned a list, in the system, of the shared parts that Flatport may give. The owner's answer:

> What do you mean explicitely allowlisting runtimes? We want flatport to be the default, before flathub. Did we allowlist runtimes for flathub?

## Options considered

1. **The order of the sources counts for shared parts too (chosen).** One rule for apps and for what they run on.
2. **A list of the parts that Flatport may give,** and Flathub for all others. Each new part would have waited for a new version of the system, and no such list was ever kept for Flathub.
3. **Each app's parts from the app's own source.** A computer would then often keep two copies of the same runtime.

## What follows from it

- **What is installed stays with its source.** A runtime that came from Flathub is updated from Flathub. Nothing is moved.
- **What goes with a runtime comes from the same source as the runtime.**
- **A silent source does not hold an install.** The next one is asked after five seconds, and the first that answers with the part gives it. So a part can come from Flathub when Flatport is slow.
- **Rouge's own parts are not touched by this.** Flatport can offer nothing under our names, as before.

## What it costs, and what is accepted

- An app from Flathub may run on Flatport's copy of a runtime, which is not the copy that its maker tried it with.
- Flatport's keys now vouch for code that apps of other sources run on, and not for its own apps alone.
- A repair of a fault in a runtime reaches these computers when Flatport has it. Whoever runs Flatport has to follow the runtimes closely.

## Links

- [specs/03-app-model.md](../specs/03-app-model.md), section 1.
- [D459](D459-three-sources-of-apps-in-one-order.md), the order of the sources; [D127](D127-flathub-direct-first.md), Flathub as the first source.
