---
id: T144
title: File index service for the quick launcher's file search (D174)
status: in-progress
owner: os coordinator
area: os
created: 2026-12-18
updated: 2026-12-18T05:46Z
---

## Goal

A service of the base system that indexes the files of a signed-in user so that the quick launcher (D174) finds a file on disk at once. Design first: what is indexed (names only at first, or contents too), where the index lives inside the user's encrypted folder so that it is never readable while the user is signed out, how changes are followed without scanning (and what a scan costs in battery and disk when one is needed), what is left out (other users, system files, caches, app-private data, network shares such as SMB), how apps' sandboxing applies to results, and the query interface the desktop calls with its speed target.

## Done when

- [ ] A design with measurements of the candidates on a large folder (time to first index, cost of following changes, query time), put to the owner where it is a product choice (Q168)
- [ ] The index service in the image, per user, inside the user's folder, with tests
- [ ] A query interface the desktop's launcher uses, meeting the agreed speed

## Log

- 2026-12-18T05:18Z The owner, the same day: "Spotlight these days on mac is extremely slow, we'll have to design the whole thing for speed speed speed from the ground up." Speed is the first constraint of the design (D174): targets with numbers, measured in every build, and a source that cannot answer within the target is not added to the list
- 2026-12-18T05:46Z Handed to an agent by the coordinator (brief names the task; own worktree and branch, never main)
<<<<<<< HEAD
=======
- 2026-12-18T05:46Z started
>>>>>>> d029b0f5 (tasks: Messages header and Tasks panels, the owner's feedback [skip ci])
