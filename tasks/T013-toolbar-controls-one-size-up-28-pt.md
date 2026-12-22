---
id: T013
title: Toolbar controls one size up (28 pt)
status: done
owner: motion agent
area: kit
created: 2026-12-16
updated: 2026-12-17T05:23Z
---

## Goal

The owner: "Let's try one size up for the controls in the toolbar, so that they're the same size as the sidebar rows." A trial: regular stays in a compare entry.

## Done when

- [ ] Checked by the orchestrator and on `main`.

## Log

- 2026-12-17T01:21Z assigned: motion agent
- 2026-12-17T05:11Z started
- 2026-12-17T05:16Z Ready for review: commit 4fd4c95 on branch t015-unified-layout, rebased on main 354ddbf (T046 as d065127 below it).
  - Controls in a toolbar given no size are large, 28 pt (scale.ts TOOLBAR_SIZE, useControlSize): Button, IconButton, TextInput/SearchField, Select, SegmentedControl.
  - Entry 'Toolbar: control size (compare)'. Check test/toolbar-size.mjs (drawn heights 28 and 24 of Back, View, Search; light and dark) 12/12 at scales 1 and 2, in snapshots.sh;
  - checks.mjs passes on the toolbar and all prototype entries at both scales; npm test: style, icons, components, canvas, prototypes all pass;
  - tasks 27/29, its 2 failures need tools/task beside kit/ (absent in a kit-only copy), not this change. To check beside T012's 28 pt sidebar rows once that lands.
- 2026-12-17T05:23Z done

## Result

A control in a toolbar with no size given is 28 pt (buttons, icon buttons, fields, selects, segmented controls); a compare entry shows it beside 24.

Checked by the coordinator on Linux (type check, unit tests, all pictures with the drawn-height check, 248 behaviour checks) and on main; the owner's canvas hot-reloaded it.

Still to look at beside the 28 pt sidebar rows once T012 lands.
