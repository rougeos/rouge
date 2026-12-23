---
id: D403
title: An account's copy of a core app that is not newer than the image's is deleted at sign-in; Flatpak is not changed
status: decided
date: 2026-12-22
decided_by: owner
supersedes: []
superseded_by: []
refined_by: []
refines: [D191]
specs:
  - specs/03-app-model.md
---

# D403: How the image's copy of a core app comes to run

At each sign-in, an account's own copy of a core app, of its runtime or of an extension is uninstalled when it is not newer than the copy in the OS image; the app's data is kept. The store installs into the account only, and only something newer than the image's. Flatpak is not changed for this.

**Status:** decided on 2026-12-22 by the owner, answering task T288 (the first of two options, the coordinator's recommendation). Not built.

## Context

[D191](D191-core-apps-start-in-the-image-as-flatpaks.md) put our core apps in the OS image as Flatpaks, with the owner's rule that the most recent copy runs: the image's, or one that an account got between OS releases.

The first trial showed that the rule does not come by itself. Flatpak looks for an app in the account's installation first and in the image's second; the first place that holds it wins, and no version is compared (read in its source at 1.18.6, and seen in every case tried). So after an OS update that brings a newer copy than the account's, the account's older copy would hide it.

The coordinator's first wording of the remedy was to "set aside" the account's copy. The owner asked:

> "Not really sure what you mean by "set aside"? Can't we just delete it? And then how would flatpak automatically launch the image version instead?"

Yes: it is deleted, and nothing more was meant. Once the account's copy is gone, Flatpak finds the app in the image's installation at the next start. The trial measured that: removing the account's copy brought the image's back, with the app's data kept.

## The options

1. **Delete at sign-in.** At each sign-in, an account's copy that is not newer than the image's is uninstalled, data kept. An OS update takes a restart and a sign-in, so this always runs before an app can start. No change to Flatpak.
2. **Change Flatpak** so that it compares the two copies at every start and runs the newer. Nothing to delete, and every way of starting an app is covered; but it is a fourth patch of ours, one that changes what Flatpak means, carried against every release.

## Why the first

The owner chose it as recommended. The coordinator's reasons for recommending it: it needs no patch, it uses behaviour of Flatpak that was measured, and a patch that changes which copy of an app runs is the kind that is hard to offer upstream and costly to carry.

## What it costs, and what was accepted

- **After going back to an older OS image, the deleted copy is not restored.** The person runs the older image's copy until the store installs the newer one into the account again. This was stated in the question and accepted with the answer.
- A step of ours at every sign-in, which must be fast and must never remove an app's data.
- A rule the store has to keep: it never installs a core app into the image's place, and never something that is not newer than the image's.
- The comparison needs a version that orders an image's copy and an account's copy of the same app. How that version is read is part of the building.

## Not tried

A real update between two images whose core apps differ in version; the trial swapped a mount instead.

## Links

- [D191](D191-core-apps-start-in-the-image-as-flatpaks.md), which this refines, with the first trial's results.
- [specs/03-app-model.md](../specs/03-app-model.md), section 4.1.
