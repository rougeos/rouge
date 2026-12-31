---
id: T2229
title: Files — Prepare the installed List check for desktop 45
status: done
owner: apps-files-list-check
area: apps
created: 2026-12-27
updated: 2026-12-27T22:18Z
parent: T1133
---

## Goal

The approved List now runs on main. OS offered to check it on desktop 45 in the same visit as the isolated T2227 thumbnail trial. Prepare a short offline rehearsal and instructions for OS, using disposable generated data.

Cover a fresh window, both widths, tall restore, live edit, keyboard selection and both sort directions. Keep this separate from cache timing. Account for the existing Files service and the restrictions on input. No access to the test machine.

## Done when

- [x] Prepare a bounded fixture and a short sequence for the operator, with enough evidence to distinguish correct sort, selection and updates at narrow and wide sizes. Identify any steps that require separate desktop support.
- [x] Rehearse offline on generated folders including early exit and cleanup. Keep writes inside the disposable folder and identify any normal account state the installed app would change for OS to review.

## Log

- 2026-12-27T22:12Z started: Reading the installed Files launch and restore paths. I will prepare generated rows and a short operator sequence without using the lab or changing the service.
- 2026-12-27T22:13Z The Files tree in desktop 45 candidate 18110657f matches main. Normal Close retires the browser and may keep its placement. A new activation opens Home. Only a desktop restore offer for a window left open can prove the saved folder and height came back together. I will separate the tall placement check from session restore.
- 2026-12-27T22:15Z The offline fixture creates four map files and a folder of 50 rows. One edit moves the selected file to the top by Size and the next to the bottom by Modified. Both edits kept the same file identity.
  - All ten rehearsal cases passed under the Apps lock. The existing folder and link were refused. An unexpected item and a replacement survived cleanup. End of input and four signals removed generated data. No Files process, desktop input or lab access.
- 2026-12-27T22:17Z I reviewed the fixture and repeated all ten offline cases. The generated names, dates, sizes and two live edits produced the same trace at every step. An unexpected entry and a replacement were preserved.
  - A normal Close retires the saved folder. Keeping the window tall across Close and a new launch checks placement only. A session restore needs a separate opportunity.
- 2026-12-27T22:17Z Ready for Apps review in build/t2229. The operator card covers six orders per width, arrow keys, two live edits, active resize past row 24 and optional placement reopen. The fixture allows five minutes for prompts and 20 seconds for cleanup.
  - The installed app can save changes to its window database, placement and normal Home thumbnail cache. Use only the ordinary test account if those effects are acceptable. Do not change the app stores or restart the session. This is separate from T2227.
- 2026-12-27T22:17Z checked: Prepare a bounded fixture and a short sequence for the operator, with enough evidence to distinguish correct sort, selection and updates at narrow and wide sizes. Identify any steps that require separate desktop support.
- 2026-12-27T22:17Z checked: Rehearse offline on generated folders including early exit and cleanup. Keep writes inside the disposable folder and identify any normal account state the installed app would change for OS to review.
- 2026-12-27T22:18Z done

## Result

Reviewed and repeated the ten fixture checks and supplied OS with the operator sequence for desktop 45. The installed List and restore checks remain on T1133.
