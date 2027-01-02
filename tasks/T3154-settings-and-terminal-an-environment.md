---
id: T3154
title: Settings and Terminal: an environment with no shared folders
status: queued
owner: apps-coordinator
area: apps
created: 2027-01-02
updated: 2027-01-02T02:29Z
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

## Log

- 2027-01-02T00:28Z Drawn on kit/t3155-environment-page: an environment is made with no folders and its last one can be removed. The page says 'This environment can’t see your files.' and the list says 'No folders'. Nothing is joined to the service.
- 2027-01-02T00:47Z Drawn in T3155's round (d4a0eb98fe): Restart, Rebuild and Remove on an environment's page, over made-up answers. Wiring needs from OS: a Restart call, Rebuild with progress and reasons, which environments can't be rebuilt yet, the size of a home, and no folders in Create and SetFolders (T3152).
- 2027-01-02T02:29Z OS’s half is done and comes with image 46 (T3152). What Settings does with it:
  - `List` says `takes_no_folder: true`. Where that is missing, on an older image, nothing offers an environment without folders.
  - Then Add works with no folder chosen, the last folder can be removed, and `folders: []` is sent. “Choose at least one folder” goes.
  - The words are “No folders from this computer”. Not “isolated”: such an environment still uses the network of the computer, localhost included. The sentence on isolated environments in the Developer Mode dialog is read again for that.
  - The dialog for apps does not say “Reopen … to use the folders” for an environment with none.
  - Terminal needs nothing: it reads an empty list, and a session with no folder.
  - It is wired with the environment’s page, once the owner has answered on T3155. Rebuild (T3153) comes in the image after 47, keeps the home inside, and does not offer to erase it.
