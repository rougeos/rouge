---
id: T657
title: App model — private temporary directories and standard temp APIs
status: queued
owner: unassigned
area: os
created: 2026-12-23
updated: 2026-12-23T06:39Z
parent: T636
---

## Goal

The owner, 2026-12-23 UTC, in T636

“One thing for the OS coordinator app model: tmp folders: can they be per-app, and have the system APIs for a new temp folder create in there? Ideally we wouldn't have apps using the systemwide /tmp.”

Please check what existing apps see, whether a system API for creating a temporary directory follows that boundary, and how to avoid dependence on shared system temporary space. Cover helpers used for Quick Look and distinguish temporary work from the rebuildable thumbnail cache.

## Done when

- [ ] Check the current image with two different apps and their helpers. Cover a Flatpak, an image app and the temporary directory selected by ordinary system and runtime APIs.
- [ ] Propose how to give each app private temporary storage, what happens to a literal /tmp path, and when it is cleared. Bring policy choices to the owner.
- [ ] Share what Files and Kit should use with both coordinators and record the result in the app model.
