---
id: T2216
title: Prepare the workspace entries for Cosmos and Onboarding
status: queued
owner: apps-store-writer
area: apps
created: 2026-12-27
updated: 2026-12-27T21:56Z
parent: T118
---

## Goal

T2112 found that the image resolver rejects both preview folders when added to the workspace without a manifest. Kit T2114 now detects that omission early. Prepare the minimal package and lock changes for each app in a private copy.

Use the dependencies of the current sample sources, including both Cosmos branches. Leave the preview branches unchanged and keep all visual decisions open. This is packaging preparation only.

## Done when

- [ ] Leave a small patch for each app that applies independently and together. Identify the source revisions, dependencies and any remaining work for a runnable browser or setup app.
- [ ] Compare the fast workspace check and the image resolver in isolated manifest fixtures before and after the changes. No dependency installation, preview verification or image build.
