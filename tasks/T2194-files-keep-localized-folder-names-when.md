---
id: T2194
title: Files — Keep localized folder names when editing Favorites
status: done
owner: apps-store-writer
area: apps
created: 2026-12-27
updated: 2026-12-27T21:03Z
parent: T658
---

## Goal

The T1690 menu sample distinguishes A/Trips/Maps and B/Trips/Maps. Its editable shortcuts still use the names on disk. Bring the T658 generated account and the T1975 translated labels together with those menus in a private copy.

Use a standard folder and a different folder whose real name matches its translation. Keep Home fixed, use the original paths for actions and show a parent only where needed. Keep the current owner previews unchanged.

## Done when

- [x] Show adding and removing shortcuts alongside the translated labels in English, German and Korean with generated account locations. Review both ordinary and narrow drawings.
- [x] Explain how to carry the account and name bindings onto the current Files branch and what still needs approval. Leave input, saved changes and installed checks for the approved design.

## Log

- 2026-12-27T20:56Z started
- 2026-12-27T20:56Z Preparing an isolated copy of the two-menu design. I will compare generated standard locations with ordinary Home and nested folders in three languages, keeping the registered T1690 example untouched.
- 2026-12-27T20:57Z The newer List has two places where the earlier name draft could lose a translation. Measured rows come from the exact-name index, and date and size sorts build their own order. I will carry the display names through both in the private copy, keeping the index unchanged.
- 2026-12-27T21:00Z The isolated Files copy passes the scoped type check. It uses generated standard locations and draft translations for the menus. The next comparison uses identical paths in all three languages, at 200 and 160 pt sidebar widths.
- 2026-12-27T21:01Z Reviewed static menu and folder drawings across English, German and Korean. The original name in parentheses distinguishes the translated Home row and title. Nested shortcuts show the translated parent where the labels match.
  - At 160 pt the German sidebar loses most of the hint and the unavailable badge leaves little of Vault. The Korean Modified column fades the minutes at both widths.
- 2026-12-27T21:02Z checked: Show adding and removing shortcuts alongside the translated labels in English, German and Korean with generated account locations. Review both ordinary and narrow drawings.
- 2026-12-27T21:03Z Both scoped type checks passed. Seven independent states in each language and width drew in light and dark, 84 pictures in total. The menu states and the two alternatives with a shortcut absent use generated data only.
  - Use the account mapping to label Home rows and the title independently of the shortcut list. Preserve labels when reading details. Compare displayed shortcut names and keep exact IDs for menu actions. Include a generated account in the website example when integrating.
  - The naming, narrow view and menus still need design review. No input, saved changes, installs or preview edits.
- 2026-12-27T21:03Z checked: Explain how to carry the account and name bindings onto the current Files branch and what still needs approval. Leave input, saved changes and installed checks for the approved design.
- 2026-12-27T21:03Z Reviewed the browser changes and sample states, repeated the scoped Files type check and confirmed the two private patches apply cleanly to 7232eae84. All six sets contain fourteen pictures each.
  - T658 records the account and name binding. Kit added the row without a button to the T1974 brief. T2196 follows the clipped minutes in Korean. Both registered T1690 examples remain unchanged.
- 2026-12-27T21:03Z done

## Result

The private comparison distinguishes translated folders from literal names in the title, List and shortcut menus. Narrow rows remain under review in T1974 and T1690. Integration follows approval.
