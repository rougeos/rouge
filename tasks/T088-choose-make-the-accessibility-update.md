---
id: T088
title: Choose: make the accessibility update cheaper
status: done
owner: kit coordinator
area: kit
created: 2026-12-17
updated: 2026-12-17T22:04Z
parent: T075
---

## Goal

With an assistive client reading a window (a screen reader, or an agent tool that reads the interface), a first visit to a 600 to 700 node screen pays about 12 ms on the drawing thread for the accessibility update.

Profiled under T075: 70% of it is one walk inside the accessibility library the renderer uses (for each node, up to the root, repeated at each level), about 8 of the 12 ms.

The owner chooses how far to go; nothing is changed before that.

## Choice

When an assistive client reads a window (a screen reader, or an agent tool reading the interface), a first visit to a heavy screen pays about 12 ms for the accessibility update;

about 8 ms of that is one slow walk inside the accessibility library the renderer uses (AccessKit).

Your canvas is not affected today (nothing reads it).

How far do we go?

1. 1: Fix the walk in a patched copy of that library carried in our renderer fork: same thread, same tree, about 8 of the 12 ms saved, a small patch with its own test (recommended)
2. 2: Do 1, and also move the update to a worker thread so the frame never waits for it (larger change; a client may lag by one update)
3. 3: Leave it for now: it only matters once something reads the windows
4. 1, and also let me draft a report to the library's maintainers for you to send

## Answer

- 2026-12-17T22:03Z option 1: 1: Fix the walk in a patched copy of that library carried in our renderer fork: same thread, same tree, about 8 of the 12 ms saved, a small patch with its own test (recommended)

## Done when

- [x] The owner has chosen.
- [ ] What was chosen is done or has its own task.

## Log

- 2026-12-17T22:00Z asked: When an assistive client reads a window (a screen reader, or an agent tool reading the interface), a first visit to a heavy screen pays about 12 ms for the accessibility update;
  - about 8 ms of that is one slow walk inside the accessibility library the renderer uses (AccessKit). Your canvas is not affected today (nothing reads it).
  - How far do we go? (1: 1: Fix the walk in a patched copy of that library carried in our renderer fork: same thread, same tree, about 8 of the 12 ms saved, a small patch with its own test (recommended); 2: 2: Do 1, and also move the update to a worker thread so the frame never waits for it (larger change; a client may lag by one update); 3: 3: Leave it for now: it only matters once something reads the windows; 4: 1, and also let me draft a report to the library's maintainers for you to send)
- 2026-12-17T22:03Z answered: option 1 (1: Fix the walk in a patched copy of that library carried in our renderer fork: same thread, same tree, about 8 of the 12 ms saved, a small patch with its own test (recommended))
- 2026-12-17T22:04Z done
- 2026-12-17T22:04Z checked: The owner has chosen.

## Result

The owner chose option 1 (2026-12-17): fix the walk in a patched copy of the library carried in our renderer fork; same thread, same tree. The work is T089.

Not chosen: a worker thread for the update, and a report to the library's maintainers.
