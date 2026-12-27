---
id: D21
title: The app model is Flatpak
status: refined
date: 2026-12-10
decided_by: owner
supersedes: []
superseded_by: []
refined_by: [D108, D124, D203, D413]
specs:
  - specs/03-app-model.md
  - specs/05-agent-runtime.md
---

# D21: The app model is Flatpak

Every app a user installs is a Flatpak. There is one way to install an app.

**Status:** decided on 2026-12-10 by the owner, on the recommendation of the app-model analysis.

## Context

The founding brief requires one app model: "either 100% Flatpak or 100% OCI".

- **Flatpak** is the established Linux format for sandboxed desktop apps. An app is built against a shared *runtime* (a versioned set of base libraries) and runs in a sandbox; it asks for anything outside the sandbox through *portals*, services that show the user a file picker, a permission prompt and so on. Flathub is its main public catalog.
- **OCI** here means running desktop apps as ordinary container images, with an app layer of our own on top of Podman.

Dev environments and agent environments are containers in either case ([05-agent-runtime.md](../specs/05-agent-runtime.md)). They are a different part of the product, not a second app model.

## Options considered

From [03-app-model.md](../specs/03-app-model.md) section 2:

| | Flatpak | OCI with our own app layer |
| --- | --- | --- |
| Apps on day one | 3,822 desktop apps on Flathub, 2,295 verified; about 88% have aarch64 builds | None; we would package every app |
| Sandbox, permissions, portal identity | Exist and are mature | All to invent, plus a change upstream so portals recognize container apps |
| Updates, signing, catalog | Built in | Ours to build |
| Per-app network policy | On or off only | Natural, one network namespace per app |
| Tooling | A different stack from dev and agent containers | One stack for apps, dev environments and agents |

## Why

The owner's answer was "App model: flatpak." No reason of the owner's own was recorded; the decision matches the analysis's recommendation, whose reasons were:

1. **Apps on day one.** An OCI-only model starts with no apps, and nobody but us would package for it.
2. **The shared work is the same either way.** Portal backends, a permission interface, a store and theme integration are needed for any sandboxed app. OCI adds a sandbox profile, app identity, a manifest format, build tooling, signing, an update service and a catalog: a multi-year effort.
3. **The layout the brief asks for is reachable with Flatpak**, with one small patch.
4. **Flatpak is maintained again**, after a stall in 2024 and early 2025, and is moving toward OCI storage itself.

## Costs and accepted consequences

- **Static permission holes.** 14% of Flathub apps ask for the whole home folder, 9% for the whole host, 5% for a deliberate escape to run commands on the host. Our layout overrides home and host access for every app ([D24](D024-app-access.md), [D26](D026-apps-read-write-user-files.md)); some apps may break.
- **Sandbox escapes** happen: a 2026 audit found a critical one, since fixed. Flatpak updates must ship quickly.
- **No per-app network namespace** today; whether per-app network policy is needed in v1 is open (Q17).
- **42% of apps use X11**, the older display protocol; whether X11 apps are allowed is open (Q11).
- **App data location is hard-coded** in Flatpak (`~/.var/app`); fitting the per-user layout needs a small patch, open as Q16.
- **Maintenance risk:** Flatpak has stalled before, and a rewrite ("Flatpak Next") may force a migration around 2027.
- We write the portal backends, the permission interface and the store ourselves.

OCI stays in two roles: as a possible way to distribute Flatpaks (Q15), and as the format of dev and agent environments.

## Supersedes and superseded by

Nothing. It closed open questions Q5 and Q13. How apps are stored per user was set later by [D32](D032-app-folders-hold-data.md) and [D34](D034-no-shared-cache.md). Refined by [D108](D108-flatpak-app-data-patch.md) (2026-12-11), which settles Q16: we carry a Flatpak patch for the app data location and offer it upstream. Q11, on X11 apps, was settled by [D118](D118-x11-through-xwayland.md). Refined by [D124](D124-all-of-flathub.md): the catalog includes all of Flathub.

## Where the detail lives

- [03-app-model.md](../specs/03-app-model.md): sections 2 (why Flatpak and not OCI), 3 (Flatpak today, its weaknesses and health), 10 (risks).
