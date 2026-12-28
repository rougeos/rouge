---
id: T2403
title: Apps: the folder where a person's services listen, given by name only
status: in-progress
owner: os-coordinator
area: os
created: 2026-12-28
updated: 2026-12-28T14:39Z
parent: T2143
---

## Goal

A service that runs for one person listens in that person's run folder. The permission ceiling says today which names in it no app is ever given.

It is turned around: a ceiling or a grant file may name only what is on a short list, and everything else there is refused. A service that is added later is then closed to apps from its first day, without anybody thinking of it.

The list starts with one name, the apps service's, which Software needs (T516, T2400). No app is given anything there today, so nothing changes for a person.

## Done when

- [ ] The lint and Flatpak's own check refuse every name under the folder that is not on the list, in a ceiling and in a grant file, seen red with the old code
- [ ] Software still reaches the apps service on an image
- [ ] os/docs/flatpak-ceiling.md says the same as the code

## Log

- 2026-12-28T14:39Z started
- 2026-12-28T14:39Z Begun, on a branch of its own (base/run-folder-list) from the nineteenth. Flatpak's own check, the lint, the page and the tests change together.
