---
id: T952
title: Files — Show where a suggested Save name will go
status: done
owner: Files dialogs agent
area: apps
created: 2026-12-23
updated: 2026-12-23T18:05Z
parent: T659
---

## Goal

A caller may suggest a folder or the file being saved. The person must see the complete destination before confirming. A suggestion cannot grant access or replace an edit already made in the dialog.

Try the T935 messages with the real Files controller and a generated Home. Keep the trial separate from the design round, portal registration and granting access.

## Done when

- [x] Compare folder, file and suggested name inputs with Kit. Check missing or unreadable folders, names that are not text and suggestions outside Home. Identify any choices still open.
- [x] Demonstrate the full destination through navigation, edits and delayed replies in two dialogs. Check replacement against the unfiltered list. A suggestion must never trigger a write.
- [x] Report the cases to T659 and Kit with repeatable results. Leave visual review, real access and changes to the scope of Home separate.

## Log

- 2026-12-23T17:59Z started
- 2026-12-23T18:00Z Read T935 and the Kit types. A non-text file basename requires an empty field in its own folder. A Save location has to be shown in full before confirmation.
  - Neither document specifies precedence for conflicting file, folder and name values or fallback for an unavailable suggestion. Keeping these cases explicit in the trial.
- 2026-12-23T18:00Z Asked Kit how toolkits handle conflicting suggestions, a missing last component and an inaccessible location. Testing these cases separately before choosing how to combine them.
- 2026-12-23T18:00Z Kit confirmed via Apps that all three hints are separate. An absent file in an existing folder is a valid new destination. If a file appears later, pinChoice returns changed. A lost parent returns folderUnavailable.
  - An isolated Linux arm64 probe returned EACCES on a real unreadable generated directory after dropping process capabilities. The trial uses the signed T946 code with the Kit T942 overlay.
- 2026-12-23T18:02Z Kit finds no stated order between conflicting hints. Qt normally sends matching values. GTK may send them separately.
  - Check an existing file as one complete suggestion. For a missing file, prefer an explicit name if present. The generated trial stays in Home. Deliberate navigation to a removable volume is separate.
- 2026-12-23T18:02Z The first Linux run distinguished a raw FF folder from a literal escape, left non-text file names blank and refused links, inaccessible folders and suggestions beyond Home. The current internal controller refuses folder and file fields and an omitted name.
  - Testing the portal suggestion reported by Apps alongside file-first and name-first alternatives. The portal itself does not dictate precedence.
- 2026-12-23T18:03Z The first full replay on Linux arm64 passed 550 counted checks. The suggested precedence chose Work/Original.txt over Other and Draft.txt for a regular file. The same competing hints with an absent file chose Other/Draft.txt. Reversing priority gives a different destination in both cases.
  - A typed edit and independent navigation survived replies in reverse order. The full snapshot caught a filtered-out conflict, ignored stale Replace after navigation and accepted only an explicit replacement on the new listing. The generated tree remained unchanged.
- 2026-12-23T18:04Z Five repeats each passed 569 counted checks and the fixture assertions on Linux arm64. The real request, controller and cache were driven through an isolated adapter. Run bash build/t952/run from the checkout. The method and trace are in build/t952/README.md and build/t952/trace.log.
  - With a fresh and reused cache, median time in ms to the full destination was 0.506 and 0.292 for a regular file, 0.813 and 0.512 for a nested byte folder and 0.641 and 0.263 for an absent name plus a separate folder. Each used 31 samples on tmpfs. Abort settled in 0.007 ms median with a held hint.
  - A held folder answer could neither override a later edit nor start another lookup after navigation or cancellation. The trial kept the byte path separate from the display labels. A new conflict or lost parent invalidated a local confirmation.
  - Sent the cases to Apps for T659 and Kit. The next implementation can prepare the initial Save location on an untouched request once precedence is agreed. Visual review, presentation timing, actual grants and changes beyond Home remain separate.
- 2026-12-23T18:04Z checked: Compare folder, file and suggested name inputs with Kit. Check missing or unreadable folders, names that are not text and suggestions outside Home. Identify any choices still open.
- 2026-12-23T18:04Z checked: Demonstrate the full destination through navigation, edits and delayed replies in two dialogs. Check replacement against the unfiltered list. A suggestion must never trigger a write.
- 2026-12-23T18:04Z blocked: Waiting for Apps to relay the trial to T659 and Kit and review the proposed precedence.
- 2026-12-23T18:04Z unblocked
- 2026-12-23T18:04Z Reviewed all five results and relayed them to Kit and T659. Use the portal suggestion in the internal controller trial. A suggested location cannot broaden the existing Home scope.
  - A name that is not text leaves the field empty in its original folder. Conflicts still use the full listing, including rows hidden by a filter.
- 2026-12-23T18:04Z checked: Report the cases to T659 and Kit with repeatable results. Leave visual review, real access and changes to the scope of Home separate.
- 2026-12-23T18:05Z done

## Result

Reviewed the five Linux arm64 runs and recorded the proposal in spec 16 on main at e06b36969. Each run passed 569 checks. Kit and T659 have the cases.
The trial exercised the controller with generated data and a simulated adapter. T954 covers the implementation. The visible dialog and access checks remain open.
