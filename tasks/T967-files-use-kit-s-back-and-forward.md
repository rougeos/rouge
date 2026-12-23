---
id: T967
title: Files — Use Kit’s Back and Forward commands
status: in-progress
owner: Files commands agent
area: apps
created: 2026-12-23
updated: 2026-12-23T18:32Z
parent: T117
---

## Goal

Adopt the shared commands from T548 in the existing Files browser. Keep the same shortcuts and handler behavior. Check the affected app against the updated build checks.

## Done when

- [ ] Keep one definition of each command and no duplicate bindings. Check previous and next locations, unavailable history and native command dispatch with the existing Files tests. Leave swipe behavior in Kit.
- [ ] Review the patch against Kit’s change notes. Verify both targets and the landing on main. Document any limitations on mouse tests.

## Log

- 2026-12-23T18:31Z started
- 2026-12-23T18:32Z At 3703f545c the Kit standard commands provide the existing Mod bracket shortcuts. STANDARD_ALTERNATES includes only Redo. Imported the commands directly for the Files toolbar and shortcut table, leaving handlers intact. Files still uses its fixed kit.minSize, supported by T439.
