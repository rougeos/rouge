---
id: T3154
title: Settings and Terminal: an environment with no shared folders
status: queued
owner: apps-coordinator
area: apps
created: 2027-01-02
updated: 2027-01-02T00:19Z
parent: T3152
---

## Goal

The apps' half of T3152.

The owner, 2027-01-01: "right now we require at least one folder in a dev env. I don't think that should be the case. There are use-cases for a 100% isolated env."

Settings keeps the last folder from being removed (`canRemove` in `apps/settings/src/environmentFolders.tsx`) and asks for one when an environment is made. Both go. How it looks is part of the round for the environment's whole page.

## Done when

- [ ] Settings creates an environment with no folders, and its last folder can be removed
- [ ] A page and a list with no folders look intended, and say in few words that the environment is on its own
- [ ] Terminal opens an environment with no folders, in its own home
- [ ] Seen on an installed image on both processors
