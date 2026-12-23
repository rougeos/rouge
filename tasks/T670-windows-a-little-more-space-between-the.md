---
id: T670
title: Windows: a little more space between the title and the subtitle
status: done
owner: t643-preview-window
area: kit
created: 2026-12-23
updated: 2026-12-23T07:04Z
---

## Goal

The owner, 2026-12-23, in T643's thread: "we might need 1 or 2 more pixels between title and subtitle in the standard window layout. Let's test changing the base control."

The base control is ToolbarTitle. Its subtitle sits 4 pt under the title's baseline today, by a top margin of -2 px.

The test shows 1 and 2 more pixels beside today's. The value the owner picks becomes the library's, for every window.

## Done when

- [ ] The owner has compared today's gap with 1 and 2 more pixels and named one; The value is on main in ToolbarTitle, and the apps side is told

## Log

- 2026-12-23T07:03Z Preparing the three spacing samples using ToolbarTitle on the existing T643 design branch. The owner’s choice goes back to Kit for the shared change.
- 2026-12-23T07:04Z done

## Result

The same request as T667, which the apps side had opened a minute earlier. T667 is the one that is kept; the test is in T643's preview.
