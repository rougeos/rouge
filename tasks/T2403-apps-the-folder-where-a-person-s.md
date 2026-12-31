---
id: T2403
title: Apps: the folder where a person's services listen, given by name only
status: done
owner: os-coordinator
area: os
created: 2026-12-28
updated: 2026-12-29T19:09Z
parent: T2143
---

## Goal

A service that runs for one person listens in that person's run folder. The permission ceiling says today which names in it no app is ever given.

It is turned around: a ceiling or a grant file may name only what is on a short list, and everything else there is refused. A service that is added later is then closed to apps from its first day, without anybody thinking of it.

The list starts with one name, the apps service's, which Software needs (T516, T2400). No app is given anything there today, so nothing changes for a person.

## Done when

- [x] The lint and Flatpak's own check refuse every name under the folder that is not on the list, in a ceiling and in a grant file, seen red with the old code
- [x] Software still reaches the apps service on an image
- [x] os/docs/flatpak-ceiling.md says the same as the code

## Log

- 2026-12-28T14:39Z started
- 2026-12-28T14:39Z Begun, on a branch of its own (base/run-folder-list) from the nineteenth. Flatpak's own check, the lint, the page and the tests change together.
- 2026-12-28T15:05Z Built, on a branch of its own (not pushed). Flatpak's own check and the lint give an app nothing under the runtime folder but what is under rouge-apps, in a ceiling, in a grant file and with OPEN-ANY.
  - Seen with the image test's own steps on a build machine, with the Flatpak before and after: before, three new names were given in both files and one with OPEN-ANY; after, none.
  - The socket that Software asks for is still given by its grant, and only that one. On an image this is still to be seen.
  - The lint's self-test: nine new cases fail with the old rule, all pass with the new one. It also compares its list with Flatpak's.
  - The page has the list and says when a name is added. No product list or test named the sound system's socket as given; the page did, and no longer does.
- 2026-12-28T15:12Z Pushed, with the image and the accounts tests (run 52322013720).
  - Next to it, not pushed yet: the lint holds a grant file that we ship to one socket or folder inside rouge-apps, to read only. Five of its cases fail without the rule.
- 2026-12-28T16:43Z checked: The lint and Flatpak's own check refuse every name under the folder that is not on the list, in a ceiling and in a grant file, seen red with the old code
- 2026-12-28T16:43Z Run 52322013720 on 3ef8f99ae read: 234 rows, 232 pass, 2 are recorded and not judged (O27, F8), none fails.
  - F9 shows the list on an image: 14 names are refused, each in a ceiling and in a grant file, and OPEN-ANY does not give them. A folder under rouge-apps is given.
  - Not shown by this run: Software reaching the apps service. No row starts Software. Its grant passes the local check only.
  - The item on the page is for the coordinator, who has read it; no run shows it.
- 2026-12-28T18:50Z In tonight's landing. Its full run is in its tests since 18:37Z; it goes to main once the red rows, all of them faults of tests, are green with their repairs on the same image.
- 2026-12-28T19:14Z checked: The lint and Flatpak's own check refuse every name under the folder that is not on the list, in a ceiling and in a grant file, seen red with the old code
- 2026-12-28T19:14Z checked: os/docs/flatpak-ceiling.md says the same as the code
- 2026-12-28T19:14Z On main (c679471ad, run 52346729081): of the folder where a person's services listen, an app is given only what a short list names, by grant and by override. Left: Software is looked at on a real computer with this image.
- 2026-12-29T19:09Z checked: Software still reaches the apps service on an image
- 2026-12-29T19:09Z Closed: an app of Software's id reaches the apps service on an image whose list names only what may be reached (row F31). The real Software is looked at on the test computer.
- 2026-12-29T19:09Z done
