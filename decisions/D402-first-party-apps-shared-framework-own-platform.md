---
id: D402
title: First-party apps share the stock platform and one framework extension, the platform is hosted by us too, and the first signing key is a workflow secret with a second signature
status: decided
date: 2026-12-22
decided_by: owner
supersedes: []
superseded_by: []
refined_by: [D406]
refines: [D203, D191]
specs:
  - specs/03-app-model.md
---

# D402: How first-party apps share the framework, where the platform comes from, and where the signing key starts

Our own apps are Flatpaks on the stock Freedesktop Platform, with our app framework as one Flatpak extension that each of them declares. We serve that platform ourselves as well, so that the core system does not depend on Flathub. The key that signs what we publish starts as a workflow secret, and every publication carries two signatures so that keys can be rotated.

**Status:** decided on 2026-12-22 by the owner, answering task T245 point by point. Point B of the same answer (where the apps are served from) is a question back to the base system's coordinator and is **not decided**: see "Still open".

## The decision, in the owner's words

> "A. Let's go with 1, but we'll host the platform ourselves too. I don't want a dependency on flathub for the core system."

> "C. We'll start with a secret, but we'll double sign so that we can rotate keys over time and move to a more secure system once the user base grows."

And on point B, which stays open:

> "B. We have an OCI registry on cloudflare that can serve flatpaks. Is there no spec for signing flatpaks already? You can look at that repo in the same org."

## Context

[D203](D203-how-our-apps-are-built-and-delivered.md) decided that most of our apps are separate Flatpaks sharing one copy of the framework, and left the framework's form to the base system. [D191](D191-core-apps-start-in-the-image-as-flatpaks.md) put the core apps, their runtime and the framework inside the OS image as a read-only Flatpak installation.

For T245 an agent built three forms and measured them offline in a VM of the development image, with throwaway test keys. The framework is 121 MB on disk and 49 MB to download.

## The options for the form (point A)

1. **The stock Freedesktop Platform, and the framework as one extension** that every app of ours declares. A framework update between OS releases costs an account 49 MB at worst and 1.3 MB as a delta. The platform's security fixes stay freedesktop-sdk's, and apps from Flathub share the same platform.
2. **One runtime of ours,** platform and framework together. One trust root and no Flathub, but we publish the whole platform at each release (about 351 MB per architecture), and with the platform in the image a framework update costs each account 262 MB to download and 822 MB of disk.
3. **The framework bundled into each app.** Least to build, but a fix to Node or the renderer becomes a release of every app.

## Why option 1, with our own hosting

The owner chose option 1, which was also the coordinator's lean for the sizes above. The owner added the condition, and its reason: no dependency on Flathub for the core system. The coordinator's question had said that until the image carries the platform, accounts would fetch it from Flathub, and asked whether that was acceptable. It is not.

So the platform that our apps run on is published by us, from the same freedesktop-sdk release the image is built from. Flathub stays a source a person may use for other apps; nothing of ours needs it.

## The signing key (point C)

The options put to the owner were a workflow secret (simple; anyone who can change a workflow on `main` can sign), a protected environment approved by the owner at each publication, or a hardware token with signing done by hand.

The owner chose the secret to start with, and gave the reason for the second signature: so that keys can be rotated, and so that signing can move to something more secure once there are users. This is a start chosen for simplicity, to be replaced.

## What it costs, and what was accepted

- We publish and store the platform (about 351 MB per architecture per freedesktop-sdk release) as well as the framework and the apps.
- A platform fix reaches our users when we publish it, not when Flathub does. Keeping up with freedesktop-sdk's point releases becomes our work for the apps' platform too, as it already is for the image.
- While the key is a workflow secret, whoever can change a workflow on `main` can sign an app. Accepted for the start.
- Two signatures mean two keys to make, keep and replace.

## Still open

- **Settled on 2026-12-23 by [D406](D406-app-source-native-format-keys-in-the-image.md): where the apps are served from (point B).** The coordinator had leaned to a signed ostree repository served as plain files. The owner points to an OCI registry of ours on Cloudflare and asks whether a signing specification for Flatpaks already exists. One does, and Flatpak 1.18.6 implements it; what it does and does not protect is put back to the owner in T245.
- **Where the second key lives:** both held by the workflow at the start, or the second kept away from it (as for the OS image's second key, [D125](D125-second-key-offline.md)). Flatpak accepts a publication that any one trusted key signed, so two signatures serve rotation, as the owner said, and do not by themselves contain a leak of a place that holds both. Put to the owner with point B.
- **No real key exists.** None is made until the owner says who makes it and where.

## Links

- [D203](D203-how-our-apps-are-built-and-delivered.md) and [D191](D191-core-apps-start-in-the-image-as-flatpaks.md), which this refines.
- [specs/03-app-model.md](../specs/03-app-model.md), section 1.
