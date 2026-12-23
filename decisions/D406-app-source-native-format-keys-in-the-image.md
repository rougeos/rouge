---
id: D406
title: First-party apps are served in Flatpak's native format as plain files on Cloudflare, and the keys that machines trust live in the OS image only
status: decided
date: 2026-12-23
decided_by: owner
supersedes: []
superseded_by: []
refined_by: []
refines: [D402]
specs:
  - specs/03-app-model.md
  - specs/17-first-party-apps.md
---

# D406: Where first-party apps are served from, and where the trusted keys live

Our apps, their shared framework and the platform they run on are published as a repository in Flatpak's native format (ostree): plain files in Cloudflare storage, with no server code. The public keys that a machine trusts for it are part of the OS image and are never copied into a person's account.

**Status:** decided on 2026-12-23 by the owner, completing task T245 (its point B, left open by [D402](D402-first-party-apps-shared-framework-own-platform.md)). Built and tested with TEST keys on 2026-12-23 (task T245, stage 2). No real key exists and nothing is published.

## The decision, in the owner's words

Choosing the first of four options, and adding the second half:

> "Native format + keys directly in image."

## Context

[D402](D402-first-party-apps-shared-framework-own-platform.md) settled the form of the shared framework, that we host the platform ourselves, and that publications carry two signatures from keys that start as workflow secrets. It left open where the apps are served from. The owner had pointed to an OCI registry of ours, already on Cloudflare, and asked whether a signing specification for Flatpaks exists.

It does, and Flatpak 1.18.6 implements it. Before choosing, the owner asked what maintaining an ostree repository costs, whether container registries do not support small updates too, how a new version is pushed, how keys are rotated in each format, and:

> "Why can't we have the key in the image, and not copy it to the account at all?"

## The options for the source

1. **The native format, as plain files on Cloudflare storage.** The list of versions is signed. An older version is refused unless it is asked for by name. Only changed files are fetched, and Flatpak's own tool makes deltas: a framework update measured 1.3 MB.
2. **The OCI registry, with a patch of ours to Flatpak.** The registry's index is not signed, so whoever controls the server decides which signed version is "the latest". Closing that is a patch we would carry. Small updates need a separate tool and a list of deltas served by the registry; not tried.
3. **The OCI registry as it works today,** accepting that the server can serve an older signed version.
4. **Trying both against real servers** before choosing.

## Why the native format

The coordinator recommended it for the signed list, the refusal of older versions, and having no patch to carry. The owner chose it and gave no further reason. The registry keeps serving the OS images.

## Why the keys can live in the image only

Usually the key of a Flatpak source is copied into the installation that uses it, here each person's own. A key changed in the image would then not reach accounts that already exist.

A source that is added without a key of its own, with checking on, trusts the keys in a folder of the system (`/usr/share/ostree/trusted.gpg.d`). Tried on the lab PC on 2026-12-23, with throwaway keys and a local source:

- with the folder empty, an install is refused; with the key in it, it succeeds, and no key is written in the account;
- with the old and the new key in the folder, an update signed by the new one is taken;
- with only the new key, an update signed by the old one is refused.

So a rotation, or the withdrawal of a stolen key, is an OS update, with no step in any account. The OCI path has no such folder.

## What it costs, and what is accepted

- **Publishing needs the repository's previous state,** so publications run one at a time, and a damaged repository has to be repaired before the next one. Pruning old versions, while keeping enough for going back, is ours to do.
- **A program running as the person can still turn the check off** in that person's own Flatpak settings, or add a key there. Tried, and it works; it is the same with a copied key. Closing it is work of its own.
- **A refused signature is silent.** Flatpak answers "Nothing to update" and reports success. Our updater and store must say it, and must also notice a source that has stopped publishing.
- **Any other source added without a key trusts our folder too.** Sources that bring their own key, Flathub among them, are not affected.
- **A trap for whoever builds it:** a source described by a `.flatpakrepo` file with no key in it is added with checking off. Ours must be added with checking on, and an image test must hold that.

## Still open

- **Where the second private key lives:** in the workflow beside the first, or kept away from it as for the OS image's second key ([D125](D125-second-key-offline.md)). Any one trusted key is enough for Flatpak, so two keys in one place serve rotation and do not contain a leak of that place.
- **Who makes the real keys and the storage, and under what address.** None exists until the owner says.

## Not tried

aarch64, real Cloudflare storage, a publishing workflow, both architectures in one repository, and an update signed by two keys at once.

## Links

- [D402](D402-first-party-apps-shared-framework-own-platform.md), which this completes; [D191](D191-core-apps-start-in-the-image-as-flatpaks.md) for the core apps in the image.
- [specs/03-app-model.md](../specs/03-app-model.md), section 1.
- Task T245, whose log holds the trials.
