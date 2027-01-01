---
id: D459
title: A new computer knows three sources of apps, Rouge's own, Flatport and Flathub, and prefers them in that order
status: decided
date: 2026-12-28
decided_by: owner
supersedes: []
superseded_by: []
refined_by: [D579]
refines: [D127, D458]
specs:
  - specs/03-app-model.md
  - specs/40-organizations.md
---

# D459: Three sources of apps, in one order

A new computer of a person's own knows three sources of apps from the start: Rouge's own, Flatport, and Flathub. Where two of them have the same app, the first in that order is the one a person gets.

**Status:** decided on 2026-12-28 by the owner, answering task T1600. On `main` since 2026-12-28, in the test and development images. Since 2027-01-01 the same order counts for the parts that apps share ([D579](D579-shared-parts-come-from-flatport-first.md)).

## Context

So far the image names one source of other makers' apps, Flathub ([D127](D127-flathub-direct-first.md)). Flatport is a second catalogue of other makers' apps, with apps that were adapted to this system and tried on it. Some are on Flathub too.

A source that is built in is trusted by every computer: its keys are how a computer checks that an app comes from there and was not changed on the way.

## The owner's answer

> option 1: Both as recommended; New consumer machines will get three repos: rouge, flatport, flathub. In that order of priority in case of conflicts. On managed machines, where we want to provide more guarantees, it might be limited to just rouge, or just rouge and flatport.

## What follows from it

- **On for everyone.** Nobody has to add Flatport by hand.
- **The order is written once, in the image,** and the service that installs apps gives the sources in that order. The store app keeps no order of its own. This part is the coordinator's.
- **An installed app stays with its source.** The order counts when an app is installed, not when it is updated. The app's page says where the app comes from and still offers the other copy.
- **Its keys stay apart from ours.** They can never sign one of Rouge's own apps, and Flatport can offer nothing under our own names.
- **A key can be replaced or withdrawn by a system update,** also in accounts that exist already.
- **Flathub's entry is the person's, its key is the system's** (added on 29 December 2026 by the base system's coordinator, task T2343; not on `main` yet). A system update puts the key right in every account and changes nothing else. A mirror that a person has set stays, and so does a source that they switched off. A mirror that signs with a key of its own needs another name than `flathub`.

## Options considered

- **Flatport first where both have an app** (chosen), since its copies are adapted and tried for this system.
- **Flathub first.** An urgent fix that Flathub has first would arrive sooner.
- **Not built in yet.**

## What it costs

- When Flathub has an urgent fix before Flatport has it, a person who installed Flatport's copy waits for it.
- One more set of keys that every computer trusts, and one more server that is asked for updates.

## Open

- **Computers that an organization manages** ([D458](D458-organizations-what-comes-first.md)): the owner says they might be limited to Rouge's own source, or to that and Flatport. Which, and who chooses, belongs to the design of T2338.

## Links

- [specs/03-app-model.md](../specs/03-app-model.md)
- [D124](D124-all-of-flathub.md), all of Flathub; [D443](D443-what-the-first-dialog-asks.md), whose apps count as confirmed
