---
id: T3015
title: Dev environments: the list says which environment still has its old folders
status: queued
owner: os-coordinator
area: os
created: 2027-01-01
updated: 2027-01-01T08:44Z
parent: T2726
---

## Goal

Found on image 38. After the folders of a running environment are changed, Settings says that it must be restarted. Only the answer to SetFolders tells this. When the person looks at another page and comes back, or opens Settings again, the note is gone, while the environment still has the old folders.

Asked for: List says for each environment whether what runs has other folders than are set, until it has been stopped or ended. The service already notes the folders of a running engine (view-<id>).

Settings will then show the note as long as it is true, with a way to restart from there. That part is designed with the owner (Apps).

## Done when

- [ ] List tells it for each environment, and no longer once the new folders are in force
- [ ] It is right after Settings or the service was started again
- [ ] Kit’s reader gives it to apps

## Log

- 2027-01-01T08:44Z Taken for an image after 39. It starts when T3010 is done, since both change the same service.
