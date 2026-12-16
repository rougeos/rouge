---
id: D144
title: A "verified" program in our own Flatpak registry, shown in the store and in the permission dialog
status: decided
date: 2026-12-15
decided_by: owner
supersedes: []
superseded_by: []
refined_by: []
refines: [D143]
specs:
  - specs/03-app-model.md
---

# D144: A "verified" program in our own Flatpak registry

Our own Flatpak registry will mark some apps as verified: apps we have scanned, apps whose source we have validated, or both. Verified apps are treated differently in the store and in the first-launch permission dialog.

**Status:** decided on 2026-12-15 by the owner. Nothing of it is built, and its criteria are not defined ([Q142](../specs/open-questions.md)).

## Context

The catalog is all of Flathub (D124), reached through Flathub's own servers at first and mirrored into our own registry later (D127), beside that registry. We do not curate Flathub, and an installed app can read and change everything in the user's `user` folder by default (D26). The first-launch permission dialog (D143) shows an app's source and whether there is a potential risk; that line needs something to stand on.

Flathub has its own "verified" mark. It means only that the developer proved they control the app's ID; it says nothing about what the app does ([specs/03-app-model.md](../specs/03-app-model.md) section 3).

## The decision, in the owner's words

> "we will have a 'verified' program in our own flatpak registry for apps that we've scanned AND/OR that we validate the source of. These will get different treatment in the store and in the dialog."

So:

1. **The program belongs to our registry.** It is our judgement, separate from Flathub's mark.
2. **Two grounds, either or both:** we scanned the app, or we validated where it comes from.
3. **Two places show it:** the store, and the first-launch permission dialog (D143).

## A possibility the owner added, not a decision

> "We might also display the flathub mark, as a lower tier."

So the store and the dialog may show two tiers: ours, and below it Flathub's own mark. Whether they do is open (Q142).

## Options considered

None were compared. The owner stated the program as a requirement.

## Why

The owner gave no reason beyond the statement. The orchestrator's reading, not the owner's words: it gives the dialog's "potential risk" line (D143) a basis, and it fits the aim of a commercial product's standard on top of an open catalog (D139).

## What it costs, and what is accepted

These are the orchestrator's observations.

- **It is a standing service, not a feature.** Scanning and validating apps, and repeating that for every update, needs people or automation for as long as the registry exists.
- **A mark is a promise.** If a verified app turns out to be harmful, the mark has misled the user. What the mark claims has to be stated narrowly, and it must be possible to withdraw it from an app already installed.
- **Two marks will coexist,** ours and Flathub's, with different meanings. If Flathub's is shown as a lower tier, as the owner suggested, the wording has to say what each one claims: Flathub's says who published the app, not what it does.
- **While Flathub is reached directly (D127),** its apps do not pass through our registry. Whether such an app can be verified by us before the mirror exists is open (Q142).

## Not decided (Q142)

- What "scanned" means: for what, with which tools, and how often.
- What validating the source means: the developer's identity, a build we reproduced from public source, or a signature.
- Whether the two grounds give one mark or two levels.
- What "different treatment" is in the store and in the dialog. D143 sets every permission to yes by default "for now"; whether unverified apps later get different defaults is open.
- Who verifies, whether developers apply, and how a mark is withdrawn.

## Relation to other decisions

- Refines D143: verified status is an input to the dialog.
- D124 and D127: the catalog this sits on.
- D138: withdrawing a mark from an installed app needs a channel from us to machines, as error reporting does in the other direction.

## Where the detail lives

- [specs/03-app-model.md](../specs/03-app-model.md) sections 5.1 and 7.
- Open: [Q142](../specs/open-questions.md).
