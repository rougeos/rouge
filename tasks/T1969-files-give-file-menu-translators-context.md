---
id: T1969
title: Files — Give File menu translators context and stage the language files
status: in-progress
owner: Files catalog agent
area: apps
created: 2026-12-27
updated: 2026-12-27T05:51Z
parent: T1924
---

## Goal

The File menu title and File kind share a single message in both drafts. A translator may need a different word. Give each a distinct meaning and refresh the source locations after T1932.

Update the offline instructions to include the generated catalogs. Keep both translations as drafts. Leave the image recipe to OS T1966.

## Done when

- [ ] Generate both catalogs from the current sources. Preserve all existing translations, check that the menu and kind have distinct IDs and useful context and that no message is stale, missing or broken.
- [ ] Stage a private copy from the documented commands and verify that the bundle can find both catalogs. Check the result with Kit and verify the change on main.

## Log

- 2026-12-27T05:50Z started: Separate the two meanings of File. Verify both built catalogs with the offline copy steps.
- 2026-12-27T05:51Z Both uses share J2eKUI7C. Kit includes the context in the ID and keeps translator notes separately. I will give each use its own context and retain the draft translations.
