---
id: T1972
title: Files — Compare translated folder labels in the Favorites design
status: done
owner: Files language agent
area: apps
created: 2026-12-27
updated: 2026-12-27T06:08Z
parent: T658
---

## Goal

Bring the standard folder and Favorites design into a private language example with the catalog support from T1921. Compare German, Korean and English labels. Account for an ordinary folder with the same translated name as a standard folder.

Keep the registered designs and the installed browser as they are. Look at the pictures before deciding what the owner needs to review.

## Done when

- [x] Show the standard folder, a similar ordinary folder and an unavailable shortcut in the translated design. Report where someone could confuse their destinations.
- [x] Review the pictures and relate the findings to T658 and T1690. Leave the interaction checks and installation for after approval.

## Log

- 2026-12-27T06:03Z started: Draw a private comparison of the proposed sidebar labels using the current translation tools.
- 2026-12-27T06:04Z The standard folder design checks for a matching translated name in Home. The Favorites design checks raw final path names when adding parent hints. I will compare an ordinary folder in Home with a nested favorite using the same name, at the original width and the proposed 160 point minimum.
- 2026-12-27T06:05Z The German Home table shows Dokumente beside Dokumente (Documents). With a favorite inside Projects instead, both sidebar destinations read Dokumente. At 160 points the unavailable badge and minus leave no visible name for Vault. Comparing Korean and English and the original width.
- 2026-12-27T06:07Z Reviewed 48 offscreen pictures in three languages, two sizes and both appearances. Korean also shows two 문서 favorites for the nested folders. English adds the parent to Documents (Projects). Icons differ in all cases.
  - The 160 point sidebar leaves too little of Vault to recognize it in all three languages. Even at 200 points, German shortens the selected name to V…. The toolbar and empty state still identify it.
  - Suggest comparing translated labels before adding the parent hint in T1690 and asking Kit to preserve name space next to the badge and action. Private comparison ready for Apps. No interaction or installation checks.
- 2026-12-27T06:08Z I compared the three nested examples and the unavailable shortcut in both widths. English adds the parent to Documents. German and Korean leave two identical names. With a 160 point sidebar, the German minus falls outside the selected row.
  - T658 and T1690 now record the naming cases. I filed the badge and action problem as T1974 with Kit. No design, interaction or installation approved by these pictures.
- 2026-12-27T06:08Z checked: Show the standard folder, a similar ordinary folder and an unavailable shortcut in the translated design. Report where someone could confuse their destinations.
- 2026-12-27T06:08Z checked: Review the pictures and relate the findings to T658 and T1690. Leave the interaction checks and installation for after approval.
- 2026-12-27T06:08Z done

## Result

Reviewed 48 generated drawings across three languages, two widths and both appearances. Home disambiguates names in the table. Nested shortcuts can share a translated label. T1690 covers the names and Kit T1974 covers the narrow unavailable row.
