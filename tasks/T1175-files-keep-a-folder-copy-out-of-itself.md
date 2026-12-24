---
id: T1175
title: Files — Keep a folder copy out of itself during the walk
status: queued
owner: Files actions agent
area: apps
created: 2026-12-24
updated: 2026-12-24T02:08Z
parent: T797
---

## Goal

Check a Files traversal against the folder creation contract from Kit T1164. A destination can be chosen inside the source, or the whole destination or a child can be moved under the source during a copy.

Use generated trees. Check what happens if a finished child has already been closed when it moves under the source. Identify how to bound open handles while comparing actual source and destination folders. Leave naming and cleanup decisions open.

## Done when

- [ ] Exercise the initial and mid-copy changes, ordinary nested and empty folders, a name conflict, and cancellation. Show where the walk stops and how it avoids following links, recopying an output, overwriting an entry or retrying an unproven creation.
- [ ] Report maximum live handles and what folder state needs to survive each descent. Distinguish tests with actual Kit operations from controlled creation results and name any remaining dependency.
