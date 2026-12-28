---
id: T2281
title: Apps — Locate actions that could delete work on the first click
status: done
owner: apps-first-click
area: apps
created: 2026-12-28
updated: 2026-12-28T02:19Z
parent: T118
---

## Goal

Kit T2210 lets a person bring a window forward without also acting on a destructive button. Check the shipped app sources and the current design work for buttons or dialog confirmations which need this marker. Keep the design rounds intact.

## Done when

- [x] Trace direct effects separately from opening a menu or asking for confirmation. Identify each missing marker at the control handling the action.
- [x] Give a short adoption list by app and active branch. Explain which interactions need checking with Kit and leave unapproved designs unchanged.

## Log

- 2026-12-28T02:12Z started
- 2026-12-28T02:14Z The five application folders on main expose no destructive first-click target. Files and Preview have navigation and viewing controls. Task Manager, Software and Settings have controllers with no such button on main.
  - The Task Manager sample calls Quit directly. Force Quit opens a marked confirmation. Tracing the other preview controls and the Kit control interfaces.
- 2026-12-28T02:17Z The preview confirms Replace, removing an app or its data, and Force Quit with a marked dialog. Ordinary Quit can let the target app ask about unsaved work. The app reset button in the Settings sample has no action yet.
  - In Cosmos the toolbar and custom palette results can remove a saved destination. Closing a tab discards its local history. The web page itself is a separate Kit task, T2239.
- 2026-12-28T02:18Z checked: Trace direct effects separately from opening a menu or asking for confirmation. Identify each missing marker at the control handling the action.
- 2026-12-28T02:18Z checked: Give a short adoption list by app and active branch. Explain which interactions need checking with Kit and leave unapproved designs unchanged.
- 2026-12-28T02:18Z Reviewed the five apps on main and 24 current design branches against Kit joint 48. Protect the Cosmos removal state on the toolbar and the matching custom palette result. Review tab closure if it discards work. Preserve the marked confirmations already in place.
  - No new Kit control is required for those actions. Check palette behavior on deactivation and page clicks under T2239. Source review only. All designs unchanged.
- 2026-12-28T02:19Z I traced removal through the stored Favorite and the Pressable result in both samples. Kit’s combined source marks the exact control and keeps the first press away from its children. I checked the existing confirmation paths and the missing Reset handler. T2058, T2189, T503 and T498 carry the integration notes.
- 2026-12-28T02:19Z done

## Result

The five apps on main have no exposed destructive control to update. Kit already provides the markers needed for the Cosmos toolbar and custom palette. The Settings prototype still needs a Reset confirmation before it can act. This was a source review. The previews remain unchanged.
