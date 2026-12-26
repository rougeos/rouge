---
id: T1163
title: Files — When should a copied folder get its final name?
status: done
owner: apps-coordinator
area: apps
created: 2026-12-24
updated: 2026-12-26T12:24Z
parent: T797
---

## Goal

A folder copy can take minutes. Another app might act on a half-filled folder as soon as it appears. A person might also want to use the files that already arrived.

Choose when to present the destination under its requested name. This choice is separate from which names to remember after a crash in T881.

## Choice

When you copy a folder called Projects, when should it get that name at the destination?

I recommend showing it as “Projects (copying)” until all its contents arrive. If the disk fills up, you can tell the copy is incomplete and keep the files that made it. If someone creates Projects before the copy finishes, Files needs to ask about the name again.

Using Projects from the start lets other apps use that path immediately. If the copy stops, the folder can look complete even when files are missing.

1. Use a temporary name until the folder is complete
2. Use the requested name from the start

Lean: 1

## Answer

- 2026-12-26T12:09Z option 2: Use the requested name from the start; I've never seen anyone do this temporary name strategy. Is that thing? What we could do is show it slightly greyed out in the UI maybe, so that it's clear it's not fully ready.

## Thread

- 2026-12-26T12:13Z agent: The temporary name was my proposal to make a partial folder recognizable in other apps. Finder uses a [faded item at the destination](https://www.macrumors.com/how-to/pause-copying-file-resume-it-later-monterey/) for an interrupted copy. I’ll use the requested name immediately and try a slightly dimmed folder with an explicit status so it also works without color.

## Done when

- [x] Record the decision and its effect on interruption and name conflicts. Coordinate the folder operations with Kit before enabling copies.

## Log

- 2026-12-24T01:46Z started
- 2026-12-24T01:46Z asked: When you copy a folder called Projects, when should it get that name at the destination? I recommend showing it as “Projects (copying)” until all its contents arrive. If the disk fills up, you can tell the copy is incomplete and keep the files that made it. If someone creates Projects before the copy finishes, Files needs to ask about the name again. Using Projects from the start lets other apps use that path immediately. If the copy stops, the folder can look complete even when files are missing. (1: Use a temporary name until the folder is complete; 2: Use the requested name from the start)
- 2026-12-26T12:09Z answered: option 2 (Use the requested name from the start); I've never seen anyone do this temporary name strategy. Is that thing? What we could do is show it slightly greyed out in the UI maybe, so that it's clear it's not fully ready.
- 2026-12-26T12:13Z Owner, 26 December 2026
  - “Use the requested name from the start”
  - “What we could do is show it slightly greyed out in the UI maybe, so that it’s clear it’s not fully ready.”
  - The name is settled. Dimming is a design trial.
- 2026-12-26T12:23Z D536 records the requested name from the start. An existing name requires conflict resolution before creating the folder. Incomplete contents need a distinct status even after interruption. Sent that requirement to Kit.
- 2026-12-26T12:23Z checked: Record the decision and its effect on interruption and name conflicts. Coordinate the folder operations with Kit before enabling copies.
- 2026-12-26T12:24Z done

## Result

D536 in fe11280ab records the requested name from the start and separate completion tracking. Kit has the requirement. Folder copying is still to be integrated.
