---
id: D204
title: An app may give a reason for each permission it asks for, and the first-launch dialog shows it
status: decided
date: 2026-12-21
decided_by: owner on the orchestrator's proposal
supersedes: []
superseded_by: []
refined_by: [D450]
refines: [D143]
specs:
  - specs/03-app-model.md
---

# D204: An app may give a reason for each permission, and the first-launch dialog shows it

An app may state, for each permission it asks for, a short reason in its own words ("Camera: to
scan a document"). The first-launch permission dialog (D143) shows that reason beside the
permission when the app gives one, and works as before when it does not.

**Status:** decided on 2026-12-21 by the owner, answering the fourth question on task T244.
Nothing of it is built.

## Context

D143 decided one permission dialog at an app's first launch, and left as possible, not decided,
that an app states why it wants each permission through extended Flatpak metadata. Q141 lists it
as point (e) of building the dialog. The proposal for how our apps are declared
(`kit/docs/proposals/app-skeleton.md`, section 2) has a place for it: the app's declaration of the
permissions it needs.

## Options considered

1. Yes: a reason per permission, written by the app's developer, shown in the dialog.
2. No: the permission names only.

## The decision, in the owner's words

Owner, 2026-12-21, answering T244: "4. Yes, when provided."

So the reason is optional: an app that gives none still gets the dialog.

## Why

The owner gave no reason beyond those words. The proposal's reason (the desktop coordinator's, not
the owner's): it costs a developer one line per permission and helps people decide.

## Costs and consequences accepted

- The text is the app's own and unchecked: an app can give a misleading reason. Whether the dialog
  marks it as the app's words, and how the verified program (D144) treats it, belong to the
  dialog's design (Q141).
- Where the reason lives in a Flatpak (its metadata, which Flatpak does not define for this) and
  how it reaches the dialog are open, with Q141.
- Reasons are text a person reads, so they will need translating like the app's other text
  (D95); how is not designed.

## Supersedes and superseded by

Refines D143; answers point (e) of Q141. Supersedes nothing.

## Where the detail lives

- [Spec 03](../specs/03-app-model.md), section 5.1.
- `kit/docs/proposals/app-skeleton.md`, sections 2 and 7; task T244.
