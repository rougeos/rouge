---
id: T2890
title: Registry: publish Flatpak runtimes to R2 using shared OSTree tooling
status: queued
owner: os-coordinator
area: os
created: 2026-12-31
updated: 2026-12-31T07:34Z
---

## Goal

Build and publish Flatpak runtimes from this repository to the Rouge R2 OSTree registry so Rouge machines (including managed machines without Flathub, D459) can resolve runtimes for Flatport and Rouge apps from Rouge's registry instead of Flathub.

Owner, 2026-12-30:

Ok, so regarding runtimes, can we start the work? Let's do it in this repo, and let's re-use the flatport tooling for the publish to R2 scripts. Get synced with the flatpak coordinator so that these scripts stay in sync.

Scope:
- Sync with flatpak-coordinator on extracting/sharing the generic OSTree-to-R2 publishing, sparse sync, signing, and GC scripts (currently publish-ostree.py, ostree_sparse.py, gc-ostree-r2.py, setup-signing.sh in flatport/catalog/tools/) as a pinned shared GitHub Action (exact repo/org placement pending owner's confirmation).
- Step 1: Export and publish org.freedesktop.Platform//26.08 (and required locale/GL/codec extensions) built from our pinned freedesktop-sdk.bst across both x86_64 and aarch64.
- Coordinate scope for org.gnome.Platform//51 and org.kde.Platform//6.10 (build from source on our freedesktop-sdk pin vs mirror/re-sign) once the owner confirms which approach to take.

## Done when

- [ ] Agree with flatpak-coordinator on the shared OSTree-to-R2 publishing script boundary (separating generic OSTree/R2/GPG/delta/GC publishing from Flatport-specific catalog/appstream logic) and pin the shared action/tooling cleanly.
- [ ] Build and publish org.freedesktop.Platform//26.08 (plus required extensions) for x86_64 and aarch64 to the Rouge R2 OSTree registry from this repo.
- [ ] Scope and execute the owner's chosen plan for org.gnome.Platform//51 and org.kde.Platform//6.10 and verify a Rouge machine installs Flatport apps without needing Flathub for runtimes.

## Log

- 2026-12-31T07:26Z Design of step 1 started (read-only): what we build, what apps need, two-sources behaviour, the publish job
- 2026-12-31T07:31Z Owner decided (2026-12-30): delay the separate Rouge registry and shared GitHub Action for now; publish the Flatpak runtimes in the Flatport registry (flatport/catalog) instead so the publishing scripts stay in one repo. OS scope becomes enabling Flatport to serve runtimes (dropping apps-only / xa.nodeps from flatport in os/files/flatpak/order + rouge-apps) and aligning the freedesktop-sdk pin / runtime handoff with flatpak-coordinator.
- 2026-12-31T07:33Z Confirmed with lead-coordinator authority (2026-12-30, per owner's call with flatpak-coordinator): build all three Flatpak runtimes from source (org.freedesktop.Platform//26.08, org.gnome.Platform//51, org.kde.Platform//6.10 + full required extensions) in flatport/catalog -> dl.flatport.org/repo/, no mirroring/re-signing from Flathub.
- 2026-12-31T07:34Z Confirmed with lead-coordinator authority (2026-12-30, per owner's call with flatpak-coordinator): zero Flathub dependency for Flatport — host all 3 runtimes + source-built extensions AND vendor/patent binary extensions (GL.nvidia-*, openh264 via extra-data manifests) in flatport/catalog -> dl.flatport.org/repo/, and switch .flatpakref RuntimeRepo to flatport.org/repo.flatpakrepo once live.
