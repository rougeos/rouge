---
id: T2633
title: Decide on per-app-isolated org.freedesktop.secrets compatibility service for Flatpaks
status: queued
owner: os coordinator
area: os
created: 2026-12-29
updated: 2026-12-29T15:39Z
---

## Goal

Decide whether Rouge should provide a per-app-isolated org.freedesktop.secrets compatibility backend (a scoped D-Bus endpoint/service where each sandboxed app can only talk to the OS and read/write its own secrets, never another app's) in addition to org.freedesktop.portal.Secret (rouge-secrets). Today Rouge's Flatpak ceiling blocks org.freedesktop.secrets completely; third-party Flatpaks from outside Flatport (and Chromium/Electron or Rust/Go apps that haven't migrated to org.freedesktop.portal.Secret) silently fall back to plaintext/unencrypted local key storage on Rouge. A per-app-isolated Secret Service backend (e.g. keyed by Flatpak app ID via the peer's sandbox metadata / cgroup, backed by ~/apps/<app-id>/secret) would let unpatched third-party apps store encrypted secrets safely without any cross-app secret sharing. Owner to decide later whether to build this on the OS side.

## Done when

- [ ] Owner decides whether Rouge should expose a per-app-isolated org.freedesktop.secrets compatibility service or stay strictly portal-only.
