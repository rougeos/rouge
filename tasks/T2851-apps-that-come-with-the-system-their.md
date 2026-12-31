---
id: T2851
title: Apps that come with the system: their names, not their technical ids, in Software
status: in-progress
owner: os-coordinator
area: os
created: 2026-12-31
updated: 2026-12-31T10:07Z
parent: T851
---

## Goal

Software lists our own apps as com.rougeos.Cosmos and com.rougeos.Store, where a person expects Cosmos and Software. Seen on the test PC with image 33.

Our apps do carry their names, in their metainfo and desktop files. The apps service answers that no name is given, most likely because Flatpak reads names from another file, which our build does not make. The version is missing in the same way.

## Done when

- [ ] The apps service gives the name of each app that comes with the system, on both architectures (the version is a question of its own, with the Apps coordinator)
- [x] A check on the built image fails when one of our apps has no name there
- [x] Software's Library shows Cosmos and Software by their names, seen on the test PC

## Log

- 2026-12-31T03:08Z started
- 2026-12-31T03:12Z Cause confirmed. Flatpak 1.18.6 takes an installed app's name and version only from files/share/app-info/xmls/ID.xml.gz when it installs it (common/flatpak-dir.c, add_appdata_to_deploy_data). Only publishing made that file, so the image's own apps had none.
- 2026-12-31T03:12Z Repair pushed on base/app-names, eb9c3298cc. The entry is packed with the app when it is built; publishing adds the release. The image's build refuses an app with no name, and G34 asks the apps service for Cosmos and Software by name.
  - Verified on Linux with Flatpak 1.18.6 and a stand-in app: with the entry the check passes, without it the check refuses. Catalogue tests 12 of 12, check-sources 54 passed, own-elements passed. No image was built, so the elements and the G34 row have not run.
- 2026-12-31T03:12Z Versions are still missing for the image's apps, and need a decision.
  - Our apps' package.json says 0.0.0 and no metainfo has a release. Proposal: the apps' coordinator gives each app a real version in package.json, and the framework's packaging writes it into the metainfo as the release, dated with the build's app-date. Nothing was invented here.
- 2026-12-31T03:13Z Merged main and pushed base/app-names to try it on an image: [integrity:G7,DL1] [aarch64] [web-engine]. G34 is not a selector of its own; it is recorded by G7's machine.
- 2026-12-31T03:22Z reworded item 1 of 'Done when'; it was: The apps service gives the name and the version of each app that comes with the system, on both architectures
- 2026-12-31T03:22Z base run 52893306966 started for 5180dcbcb6 ([integrity:G7,DL1] [aarch64] [web-engine]). The merge push before it started none: it changed no file under os/ from the branch's last.
  - Hosted job 52892282660 runs software-guest.py named on image 33's TEST image, to see the G34 row red.
  - Versions stay not given for now; the Apps coordinator wants the names alone.
- 2026-12-31T03:31Z G34's row seen red: on image 33's TEST image (hosted job 52893389954) software-guest.py named gives null for com.rougeos.Cosmos, com.rougeos.Store and com.rougeos.TestSample. All three are in the image's installation.
- 2026-12-31T04:20Z Coordinator: in image 35, whose full run goes since 04:20Z (52900457815).
- 2026-12-31T04:52Z Coordinator: run 52893306966 is read: both images built, and all 21 results of the desktop's test group passed. On the x86_64 image the apps service gives Cosmos and Software by name; the same check was red on image 33. Left: the service asked on an arm64 image, and a look at Software's Library on the test PC with image 35.
- 2026-12-31T04:52Z checked: A check on the built image fails when one of our apps has no name there
- 2026-12-31T10:07Z checked: Software's Library shows Cosmos and Software by their names, seen on the test PC
