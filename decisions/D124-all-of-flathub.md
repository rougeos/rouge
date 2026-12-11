---
id: D124
title: The app catalog includes all of Flathub
status: refined
date: 2026-12-11
decided_by: owner
supersedes: []
superseded_by: []
refined_by: [D127]
specs:
  - specs/03-app-model.md
---

# D124: The app catalog includes all of Flathub

Every app on Flathub is available in Rouge's catalog. Whether through Flathub's own servers or mirrored into our own registry is open.

**Status:** decided on 2026-12-11 by the owner. It settles part of Q15. How, at first, was decided later the same day: Flathub's own servers directly ([D127](D127-flathub-direct-first.md)). The app-policy questions of Q15 stay open.

## Context

Apps are Flatpaks ([D21](D021-flatpak.md)), and Flathub is the main public catalog of them. Q15 asked whether the catalog is all of Flathub, a curated subset, or our own mirror, and set out the trade-offs ([03-app-model.md](../specs/03-app-model.md) sections 7 and 12). The owner had mentioned earlier the same day that an OCI Flatpak registry of the project's already exists and could become a full Flathub mirror.

## Options considered

1. All of Flathub. Chosen.
2. A curated subset, for example verified apps without home or host access.

How to deliver it remains open:

- **Flathub's servers directly:** nothing to run, always current, and apps that fetch a vendor's files at install keep working; but two kinds of app source on the machine, no way for us to hold back a bad update, and users' machines talking to a third party.
- **Mirrored into our own registry:** one mechanism, control and our own signatures; but storage, bandwidth and a conversion pipeline, a lag behind upstream, and apps whose files may not be redistributed cannot be mirrored and need a client-side fetch that OCI remotes appear to lack (Q112, not verified).

The orchestrator recommended starting with Flathub's servers directly, beside our own registry, and mirroring once that control is wanted. The owner accepted that later the same day ([D127](D127-flathub-direct-first.md)).

## Why

The owner: "We will have full flathub mirror regardless. The question is whether we add their servers directly, or if we mirror the content on our own registry." No further reason was given.

## Costs and accepted consequences

- Apps that ask for broad access, such as the whole home folder, the whole host or commands on the host, are in the catalog. Whether they are allowed to keep that access is still open (Q15); the global override cancels home and host access for every app ([D24](D024-app-access.md), [D26](D026-apps-read-write-user-files.md)), and some apps may break.
- Whether proprietary apps are in scope on day one is still open (Q15).
- Mirroring makes us a redistributor, with Flathub's licensing obligations. The size of Flathub was not measured.

## Supersedes and superseded by

Supersedes nothing. It refines [D21](D021-flatpak.md) by setting the catalog. Refined by [D127](D127-flathub-direct-first.md).

## Where the detail lives

- [03-app-model.md](../specs/03-app-model.md) section 7 (distribution through OCI) and section 12 (open questions).
