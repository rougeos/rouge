---
id: T883
title: Packaging: a trial build of one of our apps under another id
status: in-progress
owner: t656-app-package
area: kit
created: 2026-12-23
updated: 2026-12-23T15:30Z
---

## Goal

`kit-react package` can make a Flatpak under an id that is not ours.

From the base's rule on ids (T527, accepted on 2026-12-23): on Rouge, an app under `com.rougeos` starts only from the image itself. So a packaged build that a developer makes of one of our apps, and installs in an account to try it, needs an id outside that namespace. `com.rougeos.Files.Devel` is still inside it.

`kit-react dev` is not a Flatpak and does not change.

## Done when

- [ ] `kit-react package` takes another id for a trial build, and the app's own names (its bus name, its entry, its folders) follow it
- [ ] The packaging guide says when it is needed

## Log

- 2026-12-23T15:30Z started
