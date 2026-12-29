---
id: T2400
title: Package: an app that uses the apps service says so
status: done
owner: kit-coordinator
area: kit
created: 2026-12-28
updated: 2026-12-28T17:38Z
parent: T2397
---

## Goal

Software talks to the service that installs apps. In its sandbox it reaches it only through a folder that its package has to ask for (`xdg-run/rouge-apps/apps`, for reading).

A package's permissions come from the app's declaration alone, and nothing edits them afterwards. So the declaration gets a field for it, and the package writes the request.

The field gives nothing by itself: the image says which app may use the service.

## Done when

- [x] An app declares that it uses the apps service, and its package asks for that one socket's folder, read-only, and nothing else
- [x] checkPackage compares it with the declaration, and refuses it for an app that does not declare it
- [x] The page for app authors says who may use it: the field asks, and the image decides

## Log

- 2026-12-28T14:25Z started
- 2026-12-28T14:25Z done
- 2026-12-28T14:26Z Withdrawn by the Kit coordinator: the base system's element adds the request for that one app, and Kit gets no field. Nothing was written; the worktree made for it is removed, its branch was never pushed. The task's state is the coordinator's to close.
- 2026-12-28T14:26Z started
- 2026-12-28T14:26Z Taken up again on the Kit coordinator's word: a field that names this one service and takes no path; the folder and the mode written in one place; an app with no grant behaves as before.
- 2026-12-28T14:34Z Ready to land: kit/usesapps-T2400 at 92dc47e12. The field is kit.usesAppsService.
  - A package then asks for filesystems=xdg-run/rouge-apps/apps:ro, written once in package.mjs, and checkPackage holds it both ways. service-files writes nothing from it: an app of the image has no sandbox. A trial build drops it.
  - On the Mac: the declaration, package, service-files, interface, create, piece and spelling tests pass, and the types are clean. Eight faults each turned their test red. No hosted or workflow run.
- 2026-12-28T14:34Z checked: An app declares that it uses the apps service, and its package asks for that one socket's folder, read-only, and nothing else
- 2026-12-28T14:34Z checked: checkPackage compares it with the declaration, and refuses it for an app that does not declare it
- 2026-12-28T14:34Z checked: The page for app authors says who may use it: the field asks, and the image decides
- 2026-12-28T15:59Z Kit coordinator: on main with the 63rd build (0076a2596). Whole runs of kit and of the compositor green on arm64 but for one known line of a check (T2396); x86_64 runs on main now.
- 2026-12-28T16:00Z done
- 2026-12-28T17:38Z done
- 2026-12-28T17:38Z Kit coordinator: the first paragraph of the Result ("Not needed, and nothing landed") is superseded; what holds is its last two paragraphs. OS corrected the first plan the same day, and T2397 has the grant.

## Result

Not needed, and nothing landed. The base system's element for Software writes the request itself, for that one app (the OS coordinator, T2397): a field in the declaration would invite every app to ask.

On main with the 63rd build. An app declares that it uses the apps service, its package asks for that one socket and nothing else, and checkPackage holds the two together.

On main with the 63rd build. An app declares that it uses the apps service (`kit.usesAppsService`), its package asks for that one socket and nothing else, and checkPackage holds the two together.

The declaration alone gives nothing: the image decides which app is granted it (T2397).
